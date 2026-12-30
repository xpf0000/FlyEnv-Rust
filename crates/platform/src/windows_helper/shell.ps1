# Adapted from WindowsHelperFallback.ts at c39c72df. The desktop binds
# both profile paths to the original user before launching the UAC child.
$fixed = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('#SHELL#')) | ConvertFrom-Json
$payload = $fixed.request
function Normalize-FlyEnvShellPath([string]$Value, [string]$Label) {
  if ([string]::IsNullOrWhiteSpace($Value) -or $Value -match "[\x00\r\n]") {
    throw "$Label is invalid"
  }
  if ($Value -match '(^|[\\/])\.\.([\\/]|$)') {
    throw "$Label contains path traversal"
  }
  return [IO.Path]::GetFullPath($Value)
}
function Test-FlyEnvShellPathEqual([string]$Left, [string]$Right) {
  return [string]::Equals($Left, $Right, [StringComparison]::OrdinalIgnoreCase)
}
function Assert-FlyEnvShellNoReparsePoint([string]$Path, [bool]$AllowCloudProfile = $false) {
  $current = [IO.Path]::GetFullPath($Path)
  while ($true) {
    if (Test-Path -LiteralPath $current) {
      $item = Get-Item -LiteralPath $current -Force
      if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
        # Cloud 例外只允许 profile 调用显式启用，不能一律放行 ReparsePoint。
        if (-not $AllowCloudProfile) { throw "FlyEnv shell path contains a reparse point: $Path" }
        if (-not ('FlyEnvProfileCloudTag' -as [type])) {
          Add-Type -TypeDefinition 'using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;
public static class FlyEnvProfileCloudTag {
  [StructLayout(LayoutKind.Sequential)] private struct AttributeTag { public uint Attributes; public uint Tag; }
  [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)]
  private static extern SafeFileHandle CreateFile(string path, uint access, uint share, IntPtr security, uint disposition, uint flags, IntPtr template);
  [DllImport("kernel32.dll", SetLastError=true)]
  private static extern bool GetFileInformationByHandleEx(SafeFileHandle handle, int kind, out AttributeTag info, uint size);
  private static Exception LastError() {
    int code = Marshal.GetLastWin32Error();
    // Win32Exception 的通用 HResult 不携带 ACCESS_DENIED；转为标准权限异常，
    // 让普通令牌失败仍能由统一执行器识别并进入用户选择的 UAC/Helper 回退。
    return code == 5 ? (Exception)new UnauthorizedAccessException("Cannot query PowerShell profile metadata") : new Win32Exception(code);
  }
  public static bool IsCloudPlaceholder(string path) {
    // OPEN_REPARSE_POINT: 查询当前对象本身，不能先沿 junction 跟随到另一个目标。
    using (SafeFileHandle handle = CreateFile(path, 0x80, 7, IntPtr.Zero, 3, 0x02200000, IntPtr.Zero)) {
      if (handle.IsInvalid) throw LastError();
      AttributeTag info;
      if (!GetFileInformationByHandleEx(handle, 9, out info, 8)) throw LastError();
      return (info.Tag & ~0x0000f000u) == 0x9000001au && (info.Tag & 0x20000000u) == 0;
    }
  }
}' -ErrorAction Stop
        }
        if (-not [FlyEnvProfileCloudTag]::IsCloudPlaceholder($current)) {
          throw "FlyEnv shell path contains a reparse point: $Path"
        }
      }
    }
    $parent = Split-Path -Parent $current
    if ([string]::IsNullOrEmpty($parent) -or (Test-FlyEnvShellPathEqual $parent $current)) {
      break
    }
    $current = $parent
  }
}
function Assert-FlyEnvPowerShellIntegrationPayload($Request) {
  $scriptPath = Normalize-FlyEnvShellPath ([string]$Request.scriptPath) 'runtime script path'
  Assert-FlyEnvShellNoReparsePoint $scriptPath
  $allowedRootValues = @($fixed.root)
  $allowed = $false
  foreach ($rawRoot in $allowedRootValues) {
    $root = [string]$rawRoot
    if ([string]::IsNullOrWhiteSpace($root) -or $root.TrimStart().StartsWith('#')) {
      continue
    }
    $expectedScript = Join-Path (Normalize-FlyEnvShellPath $root 'allowed FlyEnv root') 'bin/flyenv.ps1'
    if (Test-FlyEnvShellPathEqual $scriptPath $expectedScript) {
      $allowed = $true
      break
    }
  }
  if (-not $allowed) {
    throw "unexpected FlyEnv runtime script path: $scriptPath"
  }
  try {
    [byte[]]$scriptBytes = [Convert]::FromBase64String([string]$Request.scriptBase64)
  }
  catch {
    throw 'invalid FlyEnv runtime script content'
  }
  if ($scriptBytes.Length -eq 0 -or $scriptBytes.Length -gt 1048576) {
    throw 'invalid FlyEnv runtime script content'
  }
  $seen = @{}
  $profiles = @()
  foreach ($profile in @($Request.profiles)) {
    $edition = [string]$profile.edition
    if ($edition -ne 'windows-powershell' -and $edition -ne 'pwsh') {
      throw "unsupported PowerShell edition: $edition"
    }
    if ($seen.ContainsKey($edition)) {
      throw "duplicate PowerShell profile edition: $edition"
    }
    if ($edition -eq 'windows-powershell') {
      $expectedProfileDirectory = 'WindowsPowerShell'
      $expectedProfileFileName = 'Microsoft.PowerShell_profile.ps1'
    }
    else {
      $expectedProfileDirectory = 'PowerShell'
      $expectedProfileFileName = 'Profile.ps1'
    }
    $profilePath = Normalize-FlyEnvShellPath ([string]$profile.path) "$edition profile path"
    if (
      -not [string]::Equals([IO.Path]::GetFileName($profilePath), $expectedProfileFileName, [StringComparison]::OrdinalIgnoreCase) -or
      -not [string]::Equals([IO.Path]::GetFileName([IO.Path]::GetDirectoryName($profilePath)), $expectedProfileDirectory, [StringComparison]::OrdinalIgnoreCase)
    ) {
      throw "unexpected $edition profile path: $profilePath"
    }
    $expected = Join-Path (Join-Path $fixed.documents $expectedProfileDirectory) $expectedProfileFileName
    if (!(Test-FlyEnvShellPathEqual $profilePath $expected)) { throw 'Unexpected PowerShell profile location' }
    # Documents 来自原用户已知目录，跨账户 UAC 仍写该 profile；允许标准 Cloud 标签。
    Assert-FlyEnvShellNoReparsePoint $profilePath $true
    # The app supplies profiles from the original user Documents folder. That
    # known-folder path is authoritative; redirected Documents ancestors are
    # not required to be owned by the target SID.
    $seen[$edition] = $true
    $profiles += [PSCustomObject]@{ edition = $edition; path = $profilePath }
  }
  if ($profiles.Count -ne 2) {
    throw 'FlyEnv PowerShell integration requires both profiles'
  }
  return [PSCustomObject]@{ scriptPath = $scriptPath; scriptBase64 = [string]$Request.scriptBase64; profiles = $profiles }
}
$payload = Assert-FlyEnvPowerShellIntegrationPayload $payload
function Get-FlyEnvProfileDocument([string]$Path) {
  if (-not (Test-Path -LiteralPath $Path)) {
    return [PSCustomObject]@{ Text = ''; Encoding = 'utf8' }
  }
  [byte[]]$bytes = [IO.File]::ReadAllBytes($Path)
  if ($bytes.Length -ge 3 -and $bytes[0] -eq 0xef -and $bytes[1] -eq 0xbb -and $bytes[2] -eq 0xbf) {
    return [PSCustomObject]@{ Text = [Text.Encoding]::UTF8.GetString($bytes, 3, $bytes.Length - 3); Encoding = 'utf8bom' }
  }
  if ($bytes.Length -ge 2 -and $bytes[0] -eq 0xff -and $bytes[1] -eq 0xfe) {
    return [PSCustomObject]@{ Text = [Text.Encoding]::Unicode.GetString($bytes, 2, $bytes.Length - 2); Encoding = 'utf16le' }
  }
  if ($bytes.Length -ge 2 -and $bytes[0] -eq 0xfe -and $bytes[1] -eq 0xff) {
    return [PSCustomObject]@{ Text = [Text.Encoding]::BigEndianUnicode.GetString($bytes, 2, $bytes.Length - 2); Encoding = 'utf16be' }
  }
  return [PSCustomObject]@{ Text = [Text.Encoding]::UTF8.GetString($bytes); Encoding = 'utf8' }
}
function ConvertTo-FlyEnvProfileBytes([string]$Text, [string]$EncodingName) {
  switch ($EncodingName) {
    'utf8bom' {
      [byte[]]$body = [Text.Encoding]::UTF8.GetBytes($Text)
      [byte[]]$result = New-Object byte[] (3 + $body.Length)
      $result[0] = 0xef; $result[1] = 0xbb; $result[2] = 0xbf
      [Array]::Copy($body, 0, $result, 3, $body.Length)
      return ,$result
    }
    'utf16le' {
      [byte[]]$body = [Text.Encoding]::Unicode.GetBytes($Text)
      [byte[]]$result = New-Object byte[] (2 + $body.Length)
      $result[0] = 0xff; $result[1] = 0xfe
      [Array]::Copy($body, 0, $result, 2, $body.Length)
      return ,$result
    }
    'utf16be' {
      [byte[]]$body = [Text.Encoding]::BigEndianUnicode.GetBytes($Text)
      [byte[]]$result = New-Object byte[] (2 + $body.Length)
      $result[0] = 0xfe; $result[1] = 0xff
      [Array]::Copy($body, 0, $result, 2, $body.Length)
      return ,$result
    }
    default { return ,[Text.Encoding]::UTF8.GetBytes($Text) }
  }
}
function Write-FlyEnvAtomically([string]$Path, [byte[]]$Bytes) {
  $directory = Split-Path -Parent $Path
  [IO.Directory]::CreateDirectory($directory) | Out-Null
  $temporary = Join-Path $directory ('.flyenv-shell-' + [Guid]::NewGuid().ToString('N') + '.tmp')
  # .NET File.WriteAllBytes cannot create files in some redirected OneDrive
  # profile folders even when the PowerShell provider can write them. Use the
  # provider for the byte-preserving write, then keep the existing atomic move.
  try {
    if ($PSVersionTable.PSVersion.Major -lt 6) {
      Set-Content -LiteralPath $temporary -Value $Bytes -Encoding Byte -Force
    } else {
      Set-Content -LiteralPath $temporary -Value $Bytes -AsByteStream -Force
    }
    if (Test-Path -LiteralPath $Path) {
      try {
        [IO.File]::Replace($temporary, $Path, $null, $true)
      }
      catch {
        Move-Item -LiteralPath $temporary -Destination $Path -Force -ErrorAction Stop
      }
    }
    else {
      Move-Item -LiteralPath $temporary -Destination $Path -ErrorAction Stop
    }
  }
  finally {
    if (Test-Path -LiteralPath $temporary) {
      Remove-Item -LiteralPath $temporary -Force -ErrorAction SilentlyContinue
    }
  }
}
$scriptPath = [string]$payload.scriptPath
[byte[]]$scriptBytes = [Convert]::FromBase64String([string]$payload.scriptBase64)
$existingScript = if (Test-Path -LiteralPath $scriptPath) { [IO.File]::ReadAllBytes($scriptPath) } else { $null }
$scriptState = if ($null -ne $existingScript -and [Linq.Enumerable]::SequenceEqual([byte[]]$existingScript, [byte[]]$scriptBytes)) { 'unchanged' } else { 'updated' }
if ($scriptState -eq 'updated') {
  Write-FlyEnvAtomically $scriptPath $scriptBytes
}
$profileResults = @()
foreach ($profile in @($payload.profiles)) {
  $profilePath = [string]$profile.path
  $document = Get-FlyEnvProfileDocument $profilePath
  $source = [regex]::Replace(
    $document.Text,
    '(?im)^[\t ]*# FlyEnv Auto-Load\r?\n[\t ]*\.[\t ]+["''][^"''\r\n]*[\\/]bin[\\/]flyenv\.ps1["''][\t ]*(?:\r?\n)?',
    ''
  )
  $beginCount = [regex]::Matches($source, [regex]::Escape('# >>> FlyEnv shell integration >>>')).Count
  $endCount = [regex]::Matches($source, [regex]::Escape('# <<< FlyEnv shell integration <<<')).Count
  if ($beginCount -ne $endCount -or $beginCount -gt 1) {
    throw "ambiguous FlyEnv PowerShell profile marker blocks: $profilePath"
  }
  $newline = if ($source.Contains("`r`n")) { "`r`n" } else { "`n" }
  $profileLine = [string]::Concat(
    '$flyenvScript = ',
    [char]39,
    $scriptPath.Replace("'", "''"),
    [char]39
  )
  $block = @(
    '# >>> FlyEnv shell integration >>>',
    $profileLine,
    'if (Test-Path -LiteralPath $flyenvScript) {',
    '  . $flyenvScript',
    '}',
    '# <<< FlyEnv shell integration <<<'
  ) -join $newline
  $start = $source.IndexOf('# >>> FlyEnv shell integration >>>')
  $end = $source.IndexOf('# <<< FlyEnv shell integration <<<')
  if (($start -lt 0) -xor ($end -lt 0) -or ($end -ge 0 -and $end -lt $start)) {
    throw "incomplete FlyEnv PowerShell profile marker block: $profilePath"
  }
  if ($start -ge 0) {
    $next = $source.Substring(0, $start) + $block + $source.Substring($end + '# <<< FlyEnv shell integration <<<'.Length)
  }
  elseif ([string]::IsNullOrWhiteSpace($source)) {
    $next = $block + $newline
  }
  else {
    $next = $source + $newline + $newline + $block + $newline
  }
  $state = if ($next -ceq $document.Text) { 'unchanged' } else { 'updated' }
  if ($state -eq 'updated') {
    [byte[]]$profileBytes = ConvertTo-FlyEnvProfileBytes $next ([string]$document.Encoding)
    Write-FlyEnvAtomically $profilePath $profileBytes
  }
  $profileResults += [PSCustomObject]@{ edition = [string]$profile.edition; path = $profilePath; state = $state }
}
$flyEnvResult = [PSCustomObject]@{ scriptState = $scriptState; profiles = $profileResults }
$script:shellResult = $flyEnvResult
$global:LASTEXITCODE = 0
