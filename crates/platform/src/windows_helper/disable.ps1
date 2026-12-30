# WindowsHelperDisable.ts · FlyEnv c39c72df, adapted for the native runner.
$identity = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('#IDENTITY#')) | ConvertFrom-Json
$ErrorActionPreference = 'Stop'
$scheduler = New-Object -ComObject 'Schedule.Service'
$scheduler.Connect()
$task = $null
try { $task = $scheduler.GetFolder(([string]$identity.taskFolder)).GetTask(([string]$identity.taskName)) }
catch { if (($_.Exception.HResult -band 65535) -ne 2 -and ($_.Exception.HResult -band 65535) -ne 3) { throw } }
if ($null -ne $task) {
  # 跨账户批准 UAC 不改变目标 SID；不能按程序名或旧固定任务名批量停其他用户。
  $definition = $task.Definition
  $principal = [string]$definition.Principal.UserId
  if ($principal -notmatch '^S-1-') { $principal = (New-Object Security.Principal.NTAccount($principal)).Translate([Security.Principal.SecurityIdentifier]).Value }
  if ($principal -ne 'S-1-5-18' -or $definition.Principal.LogonType -ne 5 -or $definition.Principal.RunLevel -ne 1 -or $definition.Actions.Count -ne 1 -or $definition.Triggers.Count -ne 1 -or
      [IO.Path]::GetFullPath($definition.Actions.Item(1).Path) -ine ([string]$identity.executable) -or
      $definition.Actions.Item(1).Arguments -cne ([string]$identity.arguments)) {
    throw 'Refusing to stop an unverified FlyEnv Helper task'
  }
  $triggerSid = [string]$definition.Triggers.Item(1).UserId
  if ($triggerSid -notmatch '^S-1-') { $triggerSid = (New-Object Security.Principal.NTAccount($triggerSid)).Translate([Security.Principal.SecurityIdentifier]).Value }
  if ($triggerSid -cne ([string]$identity.sid)) { throw 'Refusing to stop another user Helper task' }
  $task.Enabled = $false
  # 先禁止自动重启，再停止。任务修改成功但进程退出失败仍必须报失败，不能伪报停用。
  $task.Stop(0)
}
#STOP_HELPER_PROCESSES#
if ($null -ne $task) {
  $deadline = [DateTime]::UtcNow.AddSeconds(10)
  while ($task.State -in @(2, 4) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 100 }
  if ($task.State -in @(2, 4) -or $task.Enabled) { throw 'FlyEnv Helper did not stop' }
}
$global:LASTEXITCODE = 0
