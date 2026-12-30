# Exercise the real ordinary/UAC script in a disposable folder. No profile is
# sourced here and no invocation touches the system execution policy.
param($original)
$ErrorActionPreference = 'Stop'
$base = [IO.Path]::Combine([IO.Path]::GetTempPath(),'FlyEnv profile '+[Guid]::NewGuid().ToString('N'))
try {
  [void][IO.Directory]::CreateDirectory($base)
  $base=(Get-Item -LiteralPath $base).FullName
  # macOS /var and /tmp are links. Use the real temp directory, preserving
  # the application's refusal to install through redirected ancestors.
  if ($base.StartsWith('/var/') -or $base.StartsWith('/tmp/')) { $base='/private'+$base }
  $plan = $original.Clone()
  $plan.root = Join-Path $base "Work'中"
  $docs = Join-Path $base 'Redirected'
  $ps5 = Join-Path $docs 'WindowsPowerShell/Microsoft.PowerShell_profile.ps1'
  $ps7 = Join-Path $docs 'PowerShell/Profile.ps1'
  $runtime = Join-Path $plan.root 'bin/flyenv.ps1'
  $plan.shellItem = @{ script=$runtime; documents=$docs; windows=$ps5; pwsh=$ps7 }
  function Invoke-Install {
    $script:shellResult = $null
    & ([ScriptBlock]::Create((New-FlyEnvOperation 'shell'))) | Out-Null
    if (!(Confirm-FlyEnvShellResult $script:shellResult)) { throw 'No shell receipt' }
    return $script:shellResult
  }
  $first=Invoke-Install
  if ($first.scriptState -cne 'updated' -or $first.profiles[0].state -cne 'updated' -or $first.profiles[1].state -cne 'updated') { throw 'Missing updates' }
  if ([IO.File]::ReadAllText($runtime) -cne $plan.shellSource) { throw 'Changed runtime bytes' }
  foreach ($variant in @([Text.UTF8Encoding]::new($false),[Text.UTF8Encoding]::new($true),[Text.Encoding]::Unicode,[Text.Encoding]::BigEndianUnicode)) {
    $prefix = 'Write-Host "你好"'+[char]13+[char]10
    [IO.File]::WriteAllText($ps5,$prefix+'# FlyEnv Auto-Load'+[char]13+[char]10+'. "C:\old\bin\flyenv.ps1"',$variant)
    $receipt = Invoke-Install
    $bytes=[IO.File]::ReadAllBytes($ps5)
    $read=[IO.File]::ReadAllText($ps5)
    $expected=[byte[]]($variant.GetPreamble()+$variant.GetBytes($read))
    if (![Linq.Enumerable]::SequenceEqual($expected,$bytes) -or !$read.StartsWith($prefix) -or
       $read.Contains('Auto-Load') -or !$read.Contains("Work''中") -or $receipt.scriptState -cne 'unchanged' -or
       $receipt.profiles[1].state -cne 'unchanged') { throw "Profile did not preserve $variant" }
    $again=Invoke-Install
    if ($again.profiles[0].state -cne 'unchanged') { throw 'Profile not idempotent' }
  }
  $bad = '# >>> FlyEnv shell integration >>>'
  [IO.File]::WriteAllText($ps7,$bad)
  [IO.File]::WriteAllText($ps5,'other text')
  try { Invoke-Install; throw 'accepted unmatched markers' }
  catch { if ($_.Exception.Message -notmatch 'ambiguous FlyEnv') { throw } }
  if ([IO.File]::ReadAllText($ps7) -cne $bad -or ![IO.File]::ReadAllText($ps5).Contains($bad)) { throw 'Unexpected partial profile result' }
  $outside=Join-Path $base 'other/PowerShell/Profile.ps1'
  $plan.shellItem.pwsh=$outside
  try { Invoke-Install; throw 'accepted outside profile' }
  catch { if ($_.Exception.Message -notmatch 'Unexpected PowerShell profile location') {throw} }
  if (Test-Path -LiteralPath $outside) { throw 'Created external profile' }
  $plan.shellItem.pwsh=$ps7
  $plan.shellItem.script=Join-Path $base 'other/bin/flyenv.ps1'
  try { Invoke-Install; throw 'accepted outside runtime' }
  catch { if ($_.Exception.Message -notmatch 'unexpected FlyEnv runtime') {throw} }
  Write-Output 'Both PowerShell editions, BOM, UTF-16, legacy blocks, repeat, partial failure and original-user targets passed'
} finally { if ([IO.Directory]::Exists($base)) { [IO.Directory]::Delete($base,$true) } }
