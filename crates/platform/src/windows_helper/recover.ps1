# WindowsHelperFallback.ts · FlyEnv c39c72df, adapted for the native runner.
$config = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('#RECOVERY#')) | ConvertFrom-Json
$dataPath = [string]$config.root
$userSid = [string]$config.sid
# Only the application-owned root captured by Rust can reach this action.
$protected = @([Environment]::SystemDirectory, $env:windir, (Join-Path ([Environment]::GetFolderPath('CommonApplicationData')) 'FlyEnv'), $env:ProgramFiles, ${env:ProgramFiles(x86)})
$full = [IO.Path]::GetFullPath($dataPath).TrimEnd('\')
if ($full -ine $dataPath -or $full -notmatch '^[a-z]:\\.+\\[^\\]+$' -or $full.Substring(2) -match ':') { throw 'Invalid FlyEnv data path' }
foreach ($item in $protected) {
  if (!$item) { continue }
  $path = [IO.Path]::GetFullPath($item).TrimEnd('\') + '\'
  if (($full+'\').StartsWith($path, [StringComparison]::OrdinalIgnoreCase) -or $path.StartsWith(($full+'\'), [StringComparison]::OrdinalIgnoreCase)) { throw 'Invalid FlyEnv data path' }
}
$part = $full
while ($part) {
  if (Test-Path -LiteralPath $part) {
    if (((Get-Item -LiteralPath $part -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw 'FlyEnv data path contains a reparse point' }
  }
  $part = Split-Path -Parent $part
}
if ([string]::IsNullOrWhiteSpace($dataPath) -or [string]::IsNullOrWhiteSpace($userSid)) {
  throw 'FlyEnv data-directory recovery arguments are invalid'
}
if (Test-Path -LiteralPath $dataPath) {
  $item = Get-Item -LiteralPath $dataPath -Force -ErrorAction Stop
  if (-not $item.PSIsContainer) {
    throw 'FlyEnv data-directory recovery target is not a directory'
  }
  if (($item.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0) {
    throw 'FlyEnv data-directory recovery target is a reparse point'
  }
}
else {
  [System.IO.Directory]::CreateDirectory($dataPath) | Out-Null
}
$item = Get-Item -LiteralPath $dataPath -Force -ErrorAction Stop
if (-not $item.PSIsContainer -or ($item.Attributes -band [System.IO.FileAttributes]::ReparsePoint) -ne 0) {
  throw 'FlyEnv data-directory recovery target is invalid after creation'
}
$acl = Get-Acl -LiteralPath $dataPath -ErrorAction Stop
$userIdentity = New-Object System.Security.Principal.SecurityIdentifier($userSid)
$rule = New-Object System.Security.AccessControl.FileSystemAccessRule($userIdentity, 'FullControl', 'ContainerInherit,ObjectInherit', 'None', 'Allow')
$acl.SetAccessRule($rule)
Set-Acl -LiteralPath $dataPath -AclObject $acl -ErrorAction Stop
$global:LASTEXITCODE = 0
