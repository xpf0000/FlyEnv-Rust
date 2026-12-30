# AppNodeFn.windowsAutoLaunch and WindowsHelperFallback.buildAutoStartScript.
# A RunAs credential can belong to a different account. Retain the original SID.
$ErrorActionPreference = 'Stop'
$config = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('#LOGIN#')) | ConvertFrom-Json
if ($config.enabled -isnot [bool] -or $config.sid -cnotmatch '^S-1-(?:\d+-)+\d+$') {
  throw 'Invalid FlyEnv login task'
}
$schtasks = [IO.Path]::Combine([Environment]::SystemDirectory,'schtasks.exe')
if (!(Test-Path -LiteralPath $schtasks -PathType Leaf)) { throw 'Windows system executable is unavailable: schtasks.exe' }
if ($config.enabled) {
  $scheduler = New-Object -ComObject 'Schedule.Service'
  $scheduler.Connect()
  $definition = $scheduler.NewTask(0)
  $definition.Settings.ExecutionTimeLimit = 'PT0S'
  $definition.Settings.DisallowStartIfOnBatteries = $false
  $definition.Settings.StopIfGoingOnBatteries = $false
  $trigger = $definition.Triggers.Create(9)
  $trigger.UserId = $config.sid
  $action = $definition.Actions.Create(0)
  $action.Path = $config.executable
  $definition.Principal.UserId = $config.sid
  $definition.Principal.LogonType = 3
  $definition.Principal.RunLevel = 0
  $scheduler.GetFolder('\').RegisterTaskDefinition('FlyEnvStartup',$definition,6,$config.sid,$null,3) | Out-Null
} else {
  & $schtasks /delete /tn FlyEnvStartup /f | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "$schtasks /delete failed with exit code $LASTEXITCODE" }
}
$global:LASTEXITCODE = 0
