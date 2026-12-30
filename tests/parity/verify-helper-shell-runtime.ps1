# Exercise the packaged Prompt in a child PowerShell, with disposable inputs.
# The real shell user and policy operations are replaced by local functions.
$ErrorActionPreference='Stop'
$dir=Join-Path $PSScriptRoot '../../crates/platform/src'
$policy=[IO.File]::ReadAllText((Join-Path $dir 'windows_environment/shell-user.ps1'))
& {
  $script:called=0
  function Get-ExecutionPolicy($Scope) {
    if ($Scope -cne 'CurrentUser') {throw 'Wrong scope'}
    return $script:state
  }
  function Set-ExecutionPolicy($Policy,$Scope,[switch]$Force) {
    if ($Scope -cne 'CurrentUser' -or !$Force -or $Policy -cne 'RemoteSigned') { throw 'Unexpected policy' }
    $script:called++
    if ($script:deny) { throw 'Injected error' }
  }
  $before=$env:FLYENV_SHELL_POLICY
  try {
    # Capture JSON as pipeline output only within this process.
    $probe=[ScriptBlock]::Create($policy.Replace('[Console]::Write((','Write-Output (('))
    foreach ($case in @(@('skip','Restricted',0),@('repair','Undefined',0),@('repair','RemoteSigned',0),@('repair','Restricted',1),@('repair','Restricted',2))) {
      $env:FLYENV_SHELL_POLICY=$case[0]
      $script:state=$case[1]
      $script:deny=$case[2] -eq 2
      $result=& $probe | ConvertFrom-Json
      if ($script:called -ne $case[2] -or $script:deny -ne $result.warning.Contains('Injected error')) { throw 'Policy warning or call count changed' }
    }
  } finally { $env:FLYENV_SHELL_POLICY=$before }
}
$tmp=Join-Path ([IO.Path]::GetTempPath()) ('FlyEnv prompt ' + [Guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($tmp)
try {
  $one=Join-Path $tmp "test ' 中"
  $two=Join-Path $tmp 'blocked'
  [void][IO.Directory]::CreateDirectory($one)
  [void][IO.Directory]::CreateDirectory($two)
  $runtime=Join-Path $tmp 'flyenv.ps1'
  [IO.File]::Copy((Join-Path $dir 'windows_helper/fly-env.ps1'),$runtime)
  $config=Join-Path $tmp '.flyenv.dir'
  [IO.File]::WriteAllText($config,(ConvertTo-Json -InputObject @($one)))
  [IO.File]::WriteAllText((Join-Path $one '.flyenv'),'$env:FLYENV_FIXTURE += '' ok''')
  [IO.File]::WriteAllText((Join-Path $two '.flyenv'),'$env:FLYENV_FIXTURE += '' unexpected''')
  $env:FLYENV_FIXTURE='start'
  Push-Location -LiteralPath $two
  try {
    . $runtime
    $null=Prompt
    if ($env:FLYENV_FIXTURE -cne 'start') {throw 'Unauthorized project ran'}
    Set-Location -LiteralPath $one
    $null=Prompt
    $null=Prompt
    if ($env:FLYENV_FIXTURE -cne 'start ok') {throw 'Expected a single load'}
    [IO.File]::WriteAllText($config,(ConvertTo-Json -InputObject @($two)))
    Set-Location -LiteralPath $two
    $null=Prompt
    Set-Location -LiteralPath $one
    $null=Prompt
    if ($env:FLYENV_FIXTURE -cne 'start ok') {throw 'Original prompt cache changed'}
  } finally {Pop-Location}
} finally { [IO.Directory]::Delete($tmp,$true) }
Write-Output 'CurrentUser policy fixture and PowerShell Prompt allow list, cache and repeated entry passed'
