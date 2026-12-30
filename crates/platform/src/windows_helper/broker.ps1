# Only the compiled-in installer and fixed business operations reach this broker.
# Original WindowsActionPipe.ts and WindowsHelperInstaller.ts, FlyEnv c39c72df.
function ConvertTo-FlyEnvData($object) {
  return [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes((ConvertTo-Json -InputObject $object -Depth 12 -Compress)))
}
# Match encoding/json's key order when signing the nested request. The
# original account supplies both exact known-folder paths before elevation.
function New-FlyEnvShellRequest {
  $item = $plan.shellItem
  $targets = @(
    [ordered]@{ edition='windows-powershell'; path=$item.windows }
    [ordered]@{ edition='pwsh'; path=$item.pwsh }
  )
  return [ordered]@{
    profiles=$targets
    scriptBase64=[Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($plan.shellSource))
    scriptPath=$item.script
  }
}
function Confirm-FlyEnvShellResult($value) {
  if ($null -eq $value -or $value -is [array] -or $value.scriptState -isnot [string] -or
      $value.scriptState -cnotin @('updated','unchanged') -or
      $value.profiles -isnot [array] -or $value.profiles.Count -ne 2) {
    throw 'helperUncertain:No confirmed PowerShell runtime result'
  }
  foreach ($expected in (New-FlyEnvShellRequest).profiles) {
    $actual = @($value.profiles | Where-Object { $_.edition -is [string] -and $_.edition -ceq $expected.edition })
    if ($actual.Count -ne 1 -or $actual[0].state -isnot [string] -or
        $actual[0].state -cnotin @('updated','unchanged') -or $actual[0].path -isnot [string] -or
        ![string]::Equals($actual[0].path, $expected.path, [StringComparison]::OrdinalIgnoreCase)) {
      throw 'helperUncertain:No confirmed PowerShell profile result'
    }
  }
  return $true
}
# The administrator credential may belong to another account. Capture
# the desktop folder before RunAs, outside the subsequent file message.
function Get-FlyEnvDesktopLocal {
  return [Environment]::GetFolderPath('LocalApplicationData')
}

function New-FlyEnvDesktopBinding([bool]$localAction) {
  $local = Get-FlyEnvDesktopLocal
  if ($local -notmatch '^[a-z]:\\' -or $local.Substring(2) -match '[\x00-\x1f\x7f<>"|?*:]|[. ]([\\/]|$)' -or
      ![String]::Equals("$local\FlyEnv-Native-PoC",$plan.root,[StringComparison]::OrdinalIgnoreCase) -or
      $identity.sid -cnotmatch '^S-1-(?:\d+-)+\d+$') { throw 'Unexpected FlyEnv desktop directory' }
  $desktop = @{local=$local; sid=$identity.sid; broker=$PID}
  $binding = @'
  $desktop = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('#DESKTOP#')) | ConvertFrom-Json
'@
  if (!$localAction) {
    $binding += [Environment]::NewLine + @'
  Add-Type -Namespace FlyEnv -Name DesktopPipe -MemberDefinition '[System.Runtime.InteropServices.DllImport("kernel32.dll", SetLastError=true)] public static extern bool GetNamedPipeServerProcessId(System.IntPtr h, out uint pid);'
  [uint32]$server = 0
  if (![FlyEnv.DesktopPipe]::GetNamedPipeServerProcessId($pipe.SafePipeHandle.DangerousGetHandle(),[ref]$server) -or
      $server -eq 0 -or $server -ne $desktop.broker) { throw 'Unexpected desktop file broker' }
'@
  }
  return $binding.Replace('#DESKTOP#',(ConvertTo-FlyEnvData $desktop)) + [Environment]::NewLine
}

function New-FlyEnvOperation([string]$operation) {
  if ($operation -eq 'shell') {
    $item = @{ root=$plan.root; documents=$plan.shellItem.documents; request=(New-FlyEnvShellRequest) }
    return $plan.shell.Replace('#SHELL#',(ConvertTo-FlyEnvData $item))
  }
  if ($operation -eq 'path') {
    return @'
  $line = $reader.ReadLine()
  if ($null -eq $line -or $line.Length -gt 1500000) { throw 'Invalid PATH payload' }
  $pathPayload = $line | ConvertFrom-Json
'@ + [Environment]::NewLine + $plan.pathWrite
  }
  if ($operation -eq 'certificate') {
    $item = @{ install=$plan.certificateItem.install; fingerprint=$plan.certificateItem.fingerprint }
    $prefix = if ($item.install) { New-FlyEnvDesktopBinding ($plan.operation -eq 'certificateLocal' -or $elevated) } else { '' }
    return $prefix + $plan.certificate.Replace('#CERTIFICATE#',(ConvertTo-FlyEnvData $item))
  }
  if ($operation -eq 'login') {
    $login = @{ sid=$identity.sid; executable=$plan.loginItem.executable; enabled=$plan.loginItem.enabled }
    return $plan.login.Replace('#LOGIN#',(ConvertTo-FlyEnvData $login))
  }
  if ($operation -eq 'hosts') {
    $prefix = if ($plan.hosts.role) { New-FlyEnvDesktopBinding $false } else { '' }
    # The C# and PowerShell text is compiled into the application. The pipe
    # carries only bounded data. The operation separately validates the
    # fixed system file, a PHP document or a private Tomcat document.
    $template = @'
  $inputLine = $reader.ReadLine()
  if ($null -eq $inputLine -or $inputLine.Length -gt 8388608) { throw 'Invalid selected file payload' }
  $action = $inputLine | ConvertFrom-Json
  Add-Type -TypeDefinition ([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('#FIXED_WINDOWS_HOSTS#')))
  if ($action.role -in @('selected-text','selected-image')) {
    $script:hostsResult = [FlyEnvWindowsHosts]::ExecutePicked($desktop.local,$action.path,$action.role,$action.method,$action.expected,$action.data)
  } elseif ($action.role -clike 'tomcat-*') {
    if ($action.launcher) { throw 'Invalid Tomcat document' }
    $script:hostsResult = [FlyEnvWindowsHosts]::ExecuteTomcat($desktop.local,$action.path,$action.role,$action.method,$action.expected,$action.data)
  } elseif ($action.role) {
    $script:hostsResult = [FlyEnvWindowsHosts]::ExecutePhp($desktop.local,$action.path,$action.role,$action.method,$action.expected,$action.data,$action.launcher)
  } else {
    $script:hostsResult = [FlyEnvWindowsHosts]::Execute($action.method,$action.expected,$action.data)
  }
  $global:LASTEXITCODE = 0
'@
    return $prefix + $template.Replace('#FIXED_WINDOWS_HOSTS#',[Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($plan.hostsSource)))
  }
  if ($operation -eq 'recover') {
    return $plan.recover.Replace('#RECOVERY#',(ConvertTo-FlyEnvData @{root=$plan.root; sid=$identity.sid}))
  }
  $paths = @($identity.executable)
  if ($operation -eq 'disable') {
    $template = $plan.disable.Replace('#IDENTITY#',(ConvertTo-FlyEnvData $identity))
  } elseif ($operation -eq 'install') {
    $paths += @($plan.primary,$plan.backup)
    $config = @{
      identity=$identity; executable=$identity.executable; helperVersion=$plan.version
      sourceExecutable=$plan.primary; backupExecutable=$plan.backup; dataPath=$plan.root
    }
    $template = $plan.install.Replace('#INSTALL_CONFIG#',(ConvertTo-FlyEnvData $config))
  } else { throw 'Unknown maintenance operation' }
  $target = @{ instanceId=$identity.instanceId; sid=$identity.sid; executablePaths=$paths }
  return $template.Replace('#STOP_HELPER_PROCESSES#',$plan.stop.Replace('#TARGET#',(ConvertTo-FlyEnvData $target)))
}

function New-FlyEnvArguments([string]$code) {
  $bytes = [Text.Encoding]::UTF8.GetBytes($code)
  $stream = [IO.MemoryStream]::new()
  try {
    $gzip = [IO.Compression.GZipStream]::new($stream,[IO.Compression.CompressionMode]::Compress,$true)
    try { $gzip.Write($bytes,0,$bytes.Length) } finally { $gzip.Dispose() }
    $compressed = [Convert]::ToBase64String($stream.ToArray())
  } finally { $stream.Dispose() }
  $loader = '& { $s = New-Object IO.MemoryStream(,[Convert]::FromBase64String(''#DATA#'')); $g = New-Object IO.Compression.GZipStream($s,[IO.Compression.CompressionMode]::Decompress); $r = New-Object IO.StreamReader($g,[Text.Encoding]::UTF8); try { $c = $r.ReadToEnd() } finally { $r.Dispose(); $g.Dispose(); $s.Dispose() }; & ([ScriptBlock]::Create($c)) }'
  $arguments = '-NoProfile -NonInteractive -Command "' + $loader.Replace('#DATA#',$compressed) + '"'
  if ($arguments.Length + $PSHOME.Length + 256 -ge 30000) { throw 'elevation_launch_failed:Windows command-line limit exceeded' }
  return $arguments
}

# Only an authenticated, unsuccessful installer result has this shape.
# Keep the short error separate so task and startup diagnostics can precede
# the full bounded output. No other business payload becomes a diagnostic.
function New-FlyEnvInstallFailure($result) {
  $diagnostic = ($result.stdout + "`n" + $result.stderr).Trim()
  $code = 'helper_execution_failed'
  $message = "Helper installer exited with code $($result.exitCode)"
  if ($diagnostic -cmatch 'FLYENV_HELPER_INSTALL_ERROR:([a-z_]+):([^\r\n]*)') {
    if ($Matches[1] -cin @('helper_binary_missing','helper_acl_invalid','helper_task_invalid',
        'helper_task_start_failed','helper_execution_failed')) { $code = $Matches[1] }
    if ($Matches[2]) { $message = $Matches[2] }
    $diagnostic = $Matches[0] + "`n" + $diagnostic
  }
  $failure = [Exception]::new($code + ':' + $message)
  $failure.Data['FlyEnvInstallerDiagnostic'] = $diagnostic
  return $failure
}

function Get-FlyEnvActionFailure([string]$operation, $info) {
  if ($null -ne $info -and !$info.childStarted) {
    if ($info.nativeErrorCode -eq 1223) { return 'elevation_uac_cancelled:Windows administrator approval was cancelled' }
    if ($operation -eq 'install' -and !$info.message) { return 'elevation_launch_failed:Windows could not launch the Helper installer' }
    return 'elevation_launch_failed:' + $info.message
  }
  if ($null -ne $info -and $info.pipeConnectFailed) {
    $message = 'elevation_pipe_connect_failed:The elevated installer could not connect to the FlyEnv result pipe'
    if ($operation -eq 'install') { $message += '. An antivirus or pipe policy may have blocked it.' }
    return $message
  }
  # An already started installer may still finish. Its exit status cannot
  # be interpreted as UAC cancellation or permission to retry the action.
  if ($operation -eq 'install') {
    return 'elevation_status_timeout:No authenticated installation result was received. The installer may still be finishing; no installation files were removed.'
  }
  return 'elevation_status_timeout:No authenticated result was received'
}

function Invoke-FlyEnvAction([string]$operation) {
  $scriptText = New-FlyEnvOperation $operation
  if ($elevated -and $operation -notin @('install','hosts')) {
    $global:LASTEXITCODE = 1
    & ([ScriptBlock]::Create($scriptText)) *>&1 | Out-Null
    if ($global:LASTEXITCODE -ne 0) { throw 'helper_execution_failed:Helper maintenance failed' }
    return
  }
  Add-Type -TypeDefinition $plan.native
  [FlyEnvActionPipe]::WatchParent($script:sourceReader)
  $name = 'FlyEnv.Install.' + [Guid]::NewGuid().ToString()
  $nonce = [Guid]::NewGuid().ToString()
  $child = $plan.child.Replace('#PIPE#',$name).Replace('#NONCE#',$nonce).Replace('#OPERATION#',$scriptText)
  $arguments = New-FlyEnvArguments $child
  $exe = [Diagnostics.Process]::GetCurrentProcess().MainModule.FileName
  $pipe = [FlyEnvActionPipe]::Create($name,$identity.sid)
  try {
    $launch = [FlyEnvActionPipe]::Launch($exe,$arguments,$true)
    while ($true) {
      $waiting = $pipe.WaitForConnectionAsync()
      while (!$waiting.Wait(50)) {
        if ($launch.IsCompleted) {
          $info = $launch.Result
          if (!$info.childStarted -or $info.pipeConnectFailed -or !$waiting.Wait(1000)) {
            throw (Get-FlyEnvActionFailure $operation $info)
          }
          break
        }
      }
      try {
        try { $hello = [FlyEnvActionPipe]::ReadLine($pipe,256,10000) } catch { continue }
        if ($hello -cne $nonce -or ![FlyEnvActionPipe]::Authenticate($pipe,$identity.sid,$true,$exe)) { continue }
        $writer = [IO.StreamWriter]::new($pipe,[Text.UTF8Encoding]::new($false),4096,$true)
        try {
          $writer.AutoFlush = $true
          $writer.WriteLine('READY')
          $bound = 131072
          if ($operation -eq 'path') {
            $writer.WriteLine((ConvertTo-Json -InputObject $plan.systemPath -Depth 6 -Compress))
          }
          if ($operation -eq 'hosts') {
            $bound = if ($plan.hosts.role -eq 'selected-text') { 7100000 } else { 1600000 }
            $writer.WriteLine(($plan.hosts | ConvertTo-Json -Compress))
          }
          $result = [FlyEnvActionPipe]::ReadLine($pipe,$bound,900000) | ConvertFrom-Json
          if ($result.nonce -cne $nonce -or ($result.exitCode -isnot [int] -and $result.exitCode -isnot [long]) -or
            $result.stdout -isnot [string] -or $result.stderr -isnot [string]) { throw 'Invalid result' }
        } catch { throw (Get-FlyEnvActionFailure $operation $null) }
        finally { $writer.Dispose() }
        if ($result.exitCode -eq 0) {
          if ($operation -eq 'shell') { return Confirm-FlyEnvShellResult $result.shell }
          if ($operation -eq 'certificate') {
            if ($result.certificate -isnot [bool]) { throw 'helperUncertain:Missing authenticated certificate result' }
            return $result.certificate
          }
          if ($operation -eq 'hosts') {
            if ($result.hosts -isnot [string]) { throw 'helperUncertain:Missing authenticated hosts result' }
            return $result.hosts
          }
          return
        }
        if ($operation -eq 'install') { throw (New-FlyEnvInstallFailure $result) }
        $details = ($result.stdout + [Environment]::NewLine + $result.stderr).Trim()
        if ($details -match 'FLYENV_HELPER_INSTALL_ERROR:([a-z_]+):([^\r\n]*)') { throw ($Matches[1] + ':' + $Matches[2]) }
        throw ('helper_execution_failed:' + $result.stderr)
      } finally { if ($pipe.IsConnected) { $pipe.Disconnect() } }
    }
  } finally { $pipe.Dispose() }
}
