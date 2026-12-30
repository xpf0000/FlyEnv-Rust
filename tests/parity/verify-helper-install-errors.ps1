# Sourced by verify-helper-windows.ps1 after loading the actual broker and
# health functions. No UAC, real scheduler, start request or elevated child.
& {
  $observed = @{ attempts=0 }
  function Assert-FlyEnvHealth { $observed.attempts++; throw $problem }
  foreach ($reason in @('helper_pipe_unreachable', 'helper_unreachable', 'helper_signature_invalid')) {
    $problem = $reason + ':last offline: example'
    $expected = if ($reason -eq 'helper_signature_invalid') { $problem } else {
      'helper_start_timeout:Timed out waiting for FlyEnv helper health: last offline: example'
    }
    $previous = $observed.attempts
    try { Wait-FlyEnvHealth 0; throw 'Expected failed health check' }
    catch {
      if ($_.Exception.Message -cne $expected -or $observed.attempts -ne $previous+1) { throw }
    }
  }
}
& {
  $lost = 'elevation_status_timeout:No authenticated installation result was received. The installer may still be finishing; no installation files were removed.'
  foreach ($case in @(
    @($null, $lost),
    @(@{childStarted=$true; nativeErrorCode=1223}, $lost),
    @(@{childStarted=$false; nativeErrorCode=1223}, 'elevation_uac_cancelled:Windows administrator approval was cancelled'),
    @(@{childStarted=$false; message='Blocked'}, 'elevation_launch_failed:Blocked'),
    @(@{childStarted=$false; message=''}, 'elevation_launch_failed:Windows could not launch the Helper installer'),
    @(@{childStarted=$true; nativeErrorCode=73; pipeConnectFailed=$true},
      'elevation_pipe_connect_failed:The elevated installer could not connect to the FlyEnv result pipe. An antivirus or pipe policy may have blocked it.'),
    @(@{childStarted=$true; nativeErrorCode=73; pipeConnectFailed=$false}, $lost)
  )) {
    $message = Get-FlyEnvActionFailure 'install' $case[0]
    if ($message -cne $case[1]) { throw "Unexpected installer launch diagnostic $message" }
  }
  if ((Get-FlyEnvActionFailure 'hosts' $null) -cne 'elevation_status_timeout:No authenticated result was received') {
    throw 'Installer advice leaked to an ordinary operation'
  }
}
& {
  $plan = @{operation='repair'}
  $script:diagnosticsReads = 0
  function Assert-FlyEnvHealth { throw 'helper_key_missing:missing' }
  function Invoke-FlyEnvAction($action) {
    if ($action -ne 'install') { throw 'Unexpected operation' }
    if ($cancelled) { throw 'elevation_uac_cancelled:cancelled' }
    throw (New-FlyEnvInstallFailure $receipt)
  }
  function Get-FlyEnvDiagnostics {
    $script:diagnosticsReads++
    if ($broken) { throw 'Diagnostics must not replace the failure' }
    return "Task state=3, LastTaskResult=1`nStartup log (test):`nlast line"
  }

  $cancelled = $true
  $broken = $false
  try { Confirm-FlyEnvReady; throw 'Expected cancellation' }
  catch { if ($_.Exception.Message -cne 'elevation_uac_cancelled:cancelled' -or $script:diagnosticsReads) { throw } }
  $cancelled = $false
  $fallback = 'Helper installer exited with code 7'
  foreach ($case in @(
    @{out='before'; err='after'; short=$fallback; body="before`nafter"},
    @{out='stdout only'; err=''; short=$fallback; body='stdout only'},
    @{out=''; err=''; short=$fallback; body=''},
    @{out=' FLyEnv_HELPER_INSTALL_ERROR:helper_acl_invalid:Bad'; err=''; short=$fallback; body='FLyEnv_HELPER_INSTALL_ERROR:helper_acl_invalid:Bad'},
    @{out='FLYENV_HELPER_INSTALL_ERROR:helper_binary_missing:'; err=''; code='helper_binary_missing'; short=$fallback;
      body="FLYENV_HELPER_INSTALL_ERROR:helper_binary_missing:`nFLYENV_HELPER_INSTALL_ERROR:helper_binary_missing:"},
    @{out="first`nFLYENV_HELPER_INSTALL_ERROR:helper_task_start_failed:Launch failed`r`nmore"; err='end';
      code='helper_task_start_failed'; short='Launch failed';
      body="FLYENV_HELPER_INSTALL_ERROR:helper_task_start_failed:Launch failed`nfirst`nFLYENV_HELPER_INSTALL_ERROR:helper_task_start_failed:Launch failed`r`nmore`nend"},
    @{out='stage'; err='FLYENV_HELPER_INSTALL_ERROR:helper_acl_invalid:中文诊断'; code='helper_acl_invalid'; short='中文诊断';
      body="FLYENV_HELPER_INSTALL_ERROR:helper_acl_invalid:中文诊断`nstage`nFLYENV_HELPER_INSTALL_ERROR:helper_acl_invalid:中文诊断"},
    @{out=''; err='FLYENV_HELPER_INSTALL_ERROR:elevation_uac_cancelled:not a cancellation'; short='not a cancellation';
      body="FLYENV_HELPER_INSTALL_ERROR:elevation_uac_cancelled:not a cancellation`nFLYENV_HELPER_INSTALL_ERROR:elevation_uac_cancelled:not a cancellation"}
  )) {
    $receipt = @{exitCode=7; stdout=$case.out; stderr=$case.err}
    $code = if ($case.code) { $case.code } else { 'helper_execution_failed' }
    foreach ($broken in @($false,$true)) {
      $expected = @($code + ':' + $case.short)
      if (!$broken) { $expected += "Task state=3, LastTaskResult=1`nStartup log (test):`nlast line" }
      if ($case.body) { $expected += $case.body }
      $previous = $script:diagnosticsReads
      $failure = ''
      try { Confirm-FlyEnvReady } catch { $failure = $_.Exception.Message }
      if ($failure -cne ($expected -join "`n") -or $script:diagnosticsReads -ne $previous + 1) {
        throw "Wrong installation diagnostic for $code (diagnostics unavailable = $broken): $failure"
      }
    }
  }
}
& {
  $identity = @{ instanceRoot = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString('N')) }
  function Get-FlyEnvTaskDiagnostic { throw ('x' * 700) }
  $task = Get-FlyEnvDiagnostics
  if ($task -cne ('Task diagnostics unavailable: Error: ' + ('x' * 505))) { throw 'Task diagnostic must be bounded to 512 characters' }
}
& {
  # Drive task.ps1 itself with a private identity. Diagnostic reads must
  # inspect the same installation paths but never start or repair a task.
  $base = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString('N'))
  $identity = @{ installationRoot=$base; instanceConfigPath=(Join-Path $base 'instance.json')
    executable=(Join-Path $base 'flyenv-helper.exe'); taskFolder='test'; taskName='user' }
  $state = @{ reads=0; starts=0 }
  $task = [PSCustomObject]@{State=3;LastTaskResult=42;Enabled=$false
    Definition=@{Principal=@{UserId='S-1-5-18'}; Actions=@{1=@{Path='other'}};Triggers=@{1=@{UserId='S-1-5-21-1'}}}}
  $task | Add-Member ScriptMethod Run { $state.starts++ }
  $scheduler = [PSCustomObject]@{}
  $scheduler | Add-Member ScriptMethod Connect {}
  $scheduler | Add-Member ScriptMethod GetFolder { param($folder)
    if ($folder -cne $identity.taskFolder -or $state.missing) { throw 'No folder' }
    return $this
  }
  $scheduler | Add-Member ScriptMethod GetTask { param($name)
    if ($name -cne $identity.taskName) { throw 'No task' }
    return $task
  }
  function New-Object([string]$ComObject) {
    if ($ComObject -cne 'Schedule.Service') { throw 'Unexpected scheduler API' }
    $state.reads++
    return $scheduler
  }
  function Get-Item([string]$LiteralPath,[switch]$Force,[string]$ErrorAction) {
    return @{ Attributes = if ($state.reparse) { [IO.FileAttributes]::ReparsePoint } else { 0 } }
  }
  function Get-Acl([string]$LiteralPath,[string]$ErrorAction) { throw 'Denied in test' }
  $state.reparse = $true
  try { Get-FlyEnvTaskDiagnostic; throw 'Ignored unsafe path' }
  catch { if ($_.Exception.Message -notlike '*contains a reparse point*') { throw } }
  $state.reparse = $false
  try { Get-FlyEnvTaskDiagnostic; throw 'Skipped ACL inspection' }
  catch { if ($_.Exception.Message -cne 'Denied in test') { throw } }
  if ($state.reads) { throw 'Scheduler reached before reading the ACL' }
  # No fixture file falls under this root. Isolate COM status handling.
  $identity.installationRoot = Join-Path $base 'unused'
  $state.missing = $true
  if ((Get-FlyEnvTaskDiagnostic) -cne 'Task missing or inaccessible') { throw 'Missing task status lost' }
  $state.missing = $false
  if ((Get-FlyEnvTaskDiagnostic) -cne 'Task state=3, LastTaskResult=42') { throw 'Stopped task status lost' }
  if ($state.reads -ne 2 -or $state.starts -ne 0 -or $identity.ContainsKey('startIfStopped')) {
    throw 'Task diagnostics must be read-only'
  }
}
Write-Output 'Ordered installer messages, cancellation, marker allowlist and bounded best-effort diagnostics passed'
