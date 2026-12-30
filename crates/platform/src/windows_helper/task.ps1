# WindowsHelperIdentity.ts · FlyEnv c39c72df, adapted for the native runner.
# 安装记录成为指纹基线前，确认它、程序及实例目录不能被普通用户改写。
# 与安装器一致，只允许 Administrators/SYSTEM 持有资产或拥有写权限。
$trustedSids = @('S-1-5-18', 'S-1-5-32-544')
$checkedPaths = @{}
$writeMask = [int64]([Security.AccessControl.FileSystemRights]::Write -bor [Security.AccessControl.FileSystemRights]::Delete -bor [Security.AccessControl.FileSystemRights]::DeleteSubdirectoriesAndFiles -bor [Security.AccessControl.FileSystemRights]::ChangePermissions -bor [Security.AccessControl.FileSystemRights]::TakeOwnership)
foreach ($asset in @($config.instanceConfigPath, $config.executable)) {
  $candidate = [string]$asset
  while ($candidate) {
    if ($checkedPaths.ContainsKey($candidate)) { break }
    $checkedPaths[$candidate] = $true
    $item = Get-Item -LiteralPath $candidate -Force -ErrorAction Stop
    if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw 'Helper installation contains a reparse point' }
    if ($candidate -ieq $config.installationRoot -or $candidate.StartsWith(([string]$config.installationRoot + '\'), [StringComparison]::OrdinalIgnoreCase)) {
      $acl = Get-Acl -LiteralPath $candidate -ErrorAction Stop
      # 程序文件按安装契约继承 bin 目录权限；目录和 instance.json 禁用继承。
      if (($candidate -ine $config.executable -and -not $acl.AreAccessRulesProtected) -or $acl.GetOwner([Security.Principal.SecurityIdentifier]).Value -notin $trustedSids) { throw 'Helper installation ACL is not protected' }
      foreach ($rule in $acl.GetAccessRules($true, $true, [Security.Principal.SecurityIdentifier])) {
        if ($rule.AccessControlType -eq [Security.AccessControl.AccessControlType]::Allow -and $rule.IdentityReference.Value -notin $trustedSids -and ([int64]$rule.FileSystemRights -band $writeMask) -ne 0) { throw 'Helper installation permits untrusted writes' }
      }
    }
    $candidate = Split-Path -Parent $candidate
  }
}
$scheduler = New-Object -ComObject 'Schedule.Service'
$scheduler.Connect()
try { $task = $scheduler.GetFolder([string]$config.taskFolder).GetTask([string]$config.taskName) }
catch {
  if ($config.diagnosticsOnly) { return 'Task missing or inaccessible' }
  throw 'Scheduled task missing or inaccessible'
}
$definition = $task.Definition
$principal = $definition.Principal.UserId
if ($principal -notmatch '^S-1-') { $principal = (New-Object Security.Principal.NTAccount($principal)).Translate([Security.Principal.SecurityIdentifier]).Value }
$action = $definition.Actions.Item(1)
$trigger = $definition.Triggers.Item(1)
$triggerSid = $trigger.UserId
if ($triggerSid -notmatch '^S-1-') { $triggerSid = (New-Object Security.Principal.NTAccount($triggerSid)).Translate([Security.Principal.SecurityIdentifier]).Value }
if ($config.diagnosticsOnly) {
  return "Task state=$([int]$task.State), LastTaskResult=$([int64]$task.LastTaskResult)"
}
& {
  if ($principal -ne 'S-1-5-18' -or $definition.Principal.LogonType -ne 5 -or $definition.Principal.RunLevel -ne 1 -or -not $task.Enabled -or $definition.Actions.Count -ne 1 -or $definition.Triggers.Count -ne 1 -or $triggerSid -ne $config.sid -or [IO.Path]::GetFullPath($action.Path) -ne [IO.Path]::GetFullPath($config.executable) -or $action.Arguments -cne $config.arguments) {
    throw 'Refusing to start an invalid helper task'
  }
  if ($config.startIfStopped -and $task.State -ne 4 -and $task.State -ne 2) { $task.Run($null) | Out-Null }
}
