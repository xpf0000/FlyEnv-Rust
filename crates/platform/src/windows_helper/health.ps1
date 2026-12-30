# WindowsHelperIdentity.ts and AppHelperCheck.ts, FlyEnv c39c72df.
function Get-FlyEnvIdentity {
  $user = [Security.Principal.WindowsIdentity]::GetCurrent()
  try {
    $sid = $user.User.Value.ToUpperInvariant()
    $common = [Environment]::GetFolderPath('CommonApplicationData')
    if (!$user.Name -or $sid -cnotmatch '^S-1-(?:\d+-)+\d+$' -or $common -notmatch '^[a-z]:[\\/]' -or
        $common.Substring(2) -match '[\x00-\x1f\x7f<>"|?*:]|[. ]([\\/]|$)') { throw 'Invalid Windows user or ProgramData' }
    $hash = [Security.Cryptography.SHA256]::Create()
    try {
      $id = [BitConverter]::ToString($hash.ComputeHash([Text.Encoding]::UTF8.GetBytes($sid))).Replace('-','').Substring(0,32).ToLowerInvariant()
    } finally { $hash.Dispose() }
    $base = Join-Path $common 'FlyEnv'
    $root = Join-Path $base "Helper\users\$id"
    return @{
      account = $user.Name; sid = $sid; instanceId = $id; instanceRoot = $root
      installationRoot = $base; executable = Join-Path $root 'bin\flyenv-helper.exe'
      instanceConfigPath = Join-Path $root 'instance.json'
      keyPath = Join-Path $root 'helper.key'; allowedRootsPath = Join-Path $root 'allowed-roots'
      taskFolder = '\FlyEnv\Helper'; taskName = $id; pipeName = "FlyEnv.Helper.$id"
      arguments = '--instance-id "' + $id + '" --expected-user-sid "' + $sid + '"'
    }
  } finally { $user.Dispose() }
}

function Assert-FlyEnvTask([bool] $start) {
  $config = $identity.Clone()
  $config.startIfStopped = $start
  try {
    $record = [IO.File]::ReadAllText($config.instanceConfigPath, [Text.Encoding]::UTF8) | ConvertFrom-Json
    if (($record.schemaVersion -isnot [int] -and $record.schemaVersion -isnot [long]) -or
        ($record.helperProtocol -isnot [int] -and $record.helperProtocol -isnot [long]) -or
        $record.sid -isnot [string] -or $record.instanceId -isnot [string] -or
        $record.pipeName -isnot [string] -or $record.helperSha256 -isnot [string] -or
        $record.schemaVersion -ne 1 -or $record.helperProtocol -ne $plan.version -or
        $record.sid -cne $config.sid -or $record.instanceId -cne $config.instanceId -or
        $record.pipeName -cne $config.pipeName -or $record.helperSha256 -notmatch '^[a-f0-9]{64}$') {
      throw 'Invalid Helper instance record'
    }
    foreach ($key in @('executable', 'keyPath', 'allowedRootsPath')) {
      if ($record.$key -isnot [string] -or [IO.Path]::GetFullPath($record.$key) -ine $config[$key]) {
        throw 'Helper instance path does not match'
      }
    }
    if ((Get-FileHash -LiteralPath $config.executable -Algorithm SHA256).Hash -ine $record.helperSha256) {
      throw 'Installed Helper integrity does not match'
    }
    & ([ScriptBlock]::Create($plan.task))
  } catch { throw ('helper_task_invalid:' + $_.Exception.Message) }
}

function Get-FlyEnvKey {
  try { $secret = [IO.File]::ReadAllBytes($identity.keyPath) }
  catch [UnauthorizedAccessException] { throw 'helper_key_inaccessible:Cannot read the Windows Helper key' }
  catch { throw 'helper_key_missing:Windows Helper key unavailable' }
  if ($secret.Length -ne 32) { throw 'helper_key_invalid:Windows Helper key must contain exactly 32 bytes' }
  return ,$secret
}

function Invoke-FlyEnvRpc([string]$method,[bool]$retried=$false) {
  $secret = Get-FlyEnvKey
  $request = [ordered]@{
    key = [Guid]::NewGuid().ToString(); module = 'helper'; function = $method; args = @()
    ts = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds(); nonce = [Guid]::NewGuid().ToString()
    clientPid = $PID; clientExe = [Diagnostics.Process]::GetCurrentProcess().MainModule.FileName
  }
  $timeout = 3000
  if ($method -eq 'ensureFlyEnvDataDirectory') {
    $request.module = 'tools'
    $request.args = @($plan.root)
    $timeout = 30000
  } elseif ($method -eq 'installFlyEnvPowerShellIntegration') {
    $request.module = 'tools'
    $request.args = @((New-FlyEnvShellRequest))
    $timeout = 30000
  } elseif ($method -in @('sslFindCertificate','sslAddTrustedCert')) {
    $request.module = 'host'
    $name = if ($method -eq 'sslFindCertificate') { 'FlyEnv-Root-CA' } else { 'FlyEnv-Root-CA.crt' }
    if ($method -eq 'sslFindCertificate' -and $null -eq $plan.certificateItem.fingerprint) {
      # SSL.ts sends just the directory for name lookup. The legacy Windows
      # helper can reject this operation. Propagate that error to the caller.
      $request.args = @($plan.certificateItem.directory)
    } else {
      $request.args = @($plan.certificateItem.directory,$name,$plan.certificateItem.fingerprint)
    }
    $timeout = 30000
  } elseif ($method -eq 'setSystemPath') {
    $request.module = 'tools'
    $other = @{}
    if ($null -ne $plan.systemPath.otherVars) {
      foreach ($property in $plan.systemPath.otherVars.PSObject.Properties) {
        if ($property.Name -cnotin @('JAVA_HOME','GRADLE_HOME','ERLANG_HOME') -or $other.Count) { throw 'Invalid companion variable' }
        $other[$property.Name] = [string]$property.Value
      }
    }
    $request.args = @([string[]]$plan.systemPath.paths,$other,[string]$plan.systemPath.expectedPath)
    $timeout = 30000
  } elseif ($method -eq 'setSystemEnv') {
    $request.module = 'tools'
    $request.args = @('FLYENV_ALIAS',[string]$plan.systemPath.aliasDir)
    $timeout = 30000
  } elseif ($method -eq 'setAutoStartWin') {
    $request.module = 'tools'
    $request.args = @($plan.loginItem.enabled,'FlyEnvStartup',$plan.loginItem.executable)
    $timeout = 30000
  } elseif ($method -in @('readFileByRoot','writeFileByRoot','writeBufferBase64ByRoot')) {
    $request.module = 'tools'
    $hostsPath = [IO.Path]::Combine([Environment]::SystemDirectory,'drivers\etc\hosts')
    if ($plan.hosts.role -eq 'selected-text' -and $method -eq 'readFileByRoot') {
      $request.args = @($plan.hosts.path,'selected-text',$plan.hosts.expected)
    } elseif ($method -eq 'writeBufferBase64ByRoot') {
      if ($plan.hosts.role -cne 'selected-image') { throw 'Invalid selected image' }
      $request.args = @($plan.hosts.path,'selected-image',$plan.hosts.data,$plan.hosts.expected)
    } elseif ($plan.hosts.role) {
      if ($method -eq 'readFileByRoot') {
        $version = if ($plan.hosts.role -clike 'tomcat-*') { 'tomcat-v1' } else { 'php-v1' }
        $request.args = @($plan.hosts.path,$plan.hosts.role,$version)
      } else {
        $request.args = @($plan.hosts.path,$plan.hosts.role,$plan.hosts.data,$plan.hosts.expected)
      }
      if ($plan.hosts.launcher) { $request.args += @($plan.hosts.launcher) }
    } elseif ($method -eq 'readFileByRoot') {
      $request.args = @($hostsPath,'hosts-v1')
    } else {
      $body = [Text.UTF8Encoding]::new($false,$true).GetString([Convert]::FromBase64String($plan.hosts.data))
      $request.args = @($hostsPath,$body,$plan.hosts.expected)
    }
    $timeout = 30000
  } elseif ($method -notin @('version','health')) { throw 'Invalid maintenance operation' }
  $json = ConvertTo-Json -InputObject $request.args -Depth 8 -Compress
  $json = $json.Replace('<','\u003c').Replace('>','\u003e').Replace('&','\u0026').Replace([string][char]0x2028,'\u2028').Replace([string][char]0x2029,'\u2029')
  $bytes = [Text.Encoding]::UTF8.GetBytes((@($request.key,$request.module,$method,$json,$request.ts,$request.nonce,$PID,$request.clientExe) -join '|'))
  $mac = [Security.Cryptography.HMACSHA256]::new($secret)
  try { $request.sig = [BitConverter]::ToString($mac.ComputeHash($bytes)).Replace('-','').ToLowerInvariant() }
  finally { $mac.Dispose(); [Array]::Clear($secret,0,$secret.Length) }
  $raw = [Text.Encoding]::UTF8.GetBytes((ConvertTo-Json -InputObject $request -Compress -Depth 8))
  if ($raw.Length -gt 1048576) { throw 'helper_execution_failed:Encoded request exceeds the 1 MiB Helper message limit' }
  $replyLimit = if ($method -eq 'readFileByRoot' -and $plan.hosts.role -eq 'selected-text') { 7100000 } elseif ($method -eq 'readFileByRoot') { 1600000 } else { 1048576 }
  $stream = [IO.Pipes.NamedPipeClientStream]::new('.', $identity.pipeName, [IO.Pipes.PipeDirection]::InOut,
    [IO.Pipes.PipeOptions]::Asynchronous, [Security.Principal.TokenImpersonationLevel]::Identification)
  $clock = [Diagnostics.Stopwatch]::StartNew()
  $sent = $false
  $buffer = [IO.MemoryStream]::new()
  try {
    $stream.Connect($timeout)
    $sent = $true
    $write = $stream.WriteAsync($raw,0,$raw.Length)
    if (!$write.Wait([int][Math]::Max([long]1,($timeout - $clock.ElapsedMilliseconds)))) { throw 'Write deadline expired' }
    $block = [byte[]]::new(4096)
    do {
      $left = $timeout - $clock.ElapsedMilliseconds
      if ($left -le 0) { throw 'Read deadline expired' }
      $read = $stream.ReadAsync($block,0,$block.Length)
      if (!$read.Wait([int]$left)) { throw 'Read deadline expired' }
      if ($read.Result -gt 0) { $buffer.Write($block,0,$read.Result) }
      if ($buffer.Length -gt $replyLimit) { throw 'Oversized reply' }
    } while ($read.Result -gt 0)
    if (!$buffer.Length) { throw 'No response from Helper' }
  } catch {
    if ($sent -and $request.module -ne 'helper') { throw 'helperUncertain:No confirmed Helper result' }
    throw ('helper_pipe_unreachable:' + $_.Exception.Message)
  } finally { $stream.Dispose(); $buffer.Dispose() }
  $checking = $request.module -eq 'helper'
  $badReply = if ($checking) { 'helper_execution_failed' } else { 'helperUncertain' }
  try {
    $decoded = [Text.UTF8Encoding]::new($false,$true).GetString($buffer.ToArray()).Trim()
    if (!$decoded.StartsWith('{')) { throw 'Expected an object' }
    $result = $decoded | ConvertFrom-Json
  } catch { throw ($badReply + ':Invalid Helper reply') }
  if ($result.key -isnot [string] -or $result.key -cne $request.key -or ($result.code -isnot [int] -and $result.code -isnot [long])) {
    throw ($badReply + ':Invalid Helper reply key or status')
  }
  if ($result.code -ne 0) {
    $detail = [string]$result.msg
    if ($checking) {
      if ($detail -match 'signature') { throw ('helper_signature_invalid:' + $detail) }
      if ($method -eq 'health') { throw ('helper_health_invalid:' + $detail) }
      if ($detail -match 'allow-roots|trusted roots|allowed roots') { throw ('helper_acl_invalid:' + $detail) }
    } else {
      if ($result.code -ne 1 -or $result.msg -isnot [string]) { throw 'helperUncertain:Invalid Helper rejection' }
      if ($result.msg -ceq 'invalid signature') {
        if (!$retried) { return Invoke-FlyEnvRpc $method $true }
        throw 'helper_signature_invalid:Invalid Helper signature'
      }
    }
    throw ('helper_execution_failed:' + $detail)
  }
  if ($method -eq 'installFlyEnvPowerShellIntegration') { return Confirm-FlyEnvShellResult $result.data }
  if ($method -eq 'sslFindCertificate' -and $result.data -isnot [bool]) { throw 'helperUncertain:Missing certificate query result' }
  if ($method -in @('ensureFlyEnvDataDirectory','setAutoStartWin','setSystemPath','setSystemEnv','sslAddTrustedCert') -and
      ($result.data -isnot [bool] -or !$result.data)) { throw 'helperUncertain:No confirmed action result' }
  if ($method -in @('writeFileByRoot','writeBufferBase64ByRoot') -and
      ($result.data -isnot [string] -or $result.data -cnotin @('changed','unchanged'))) {
    throw 'helperUncertain:No confirmed hosts write'
  }
  if ($result.data -is [array]) { throw ($badReply + ':Unexpected array result') }
  return $result.data
}

function Assert-FlyEnvHealth {
  $key = Get-FlyEnvKey
  [Array]::Clear($key,0,$key.Length)
  Assert-FlyEnvTask $false
  $version = Invoke-FlyEnvRpc 'version'
  if (($version -isnot [int] -and $version -isnot [long]) -or $version -ne $plan.version) {
    throw 'helper_version_mismatch:Helper version does not match FlyEnv'
  }
  $health = Invoke-FlyEnvRpc 'health'
  if (($health.pid -isnot [int] -and $health.pid -isnot [long]) -or $health.pid -le 0 -or
      ($health.version -isnot [int] -and $health.version -isnot [long]) -or $health.version -ne $plan.version -or
      $health.sid -isnot [string] -or $health.instanceId -isnot [string] -or
      $health.sid -cne $identity.sid -or $health.instanceId -cne $identity.instanceId) {
    throw 'helper_health_invalid:Helper instance does not match the original Windows account'
  }
}

function Wait-FlyEnvHealth([int]$seconds) {
  $delay = 250
  $clock = [Diagnostics.Stopwatch]::StartNew()
  while ($true) {
    try { Assert-FlyEnvHealth; return }
    catch {
      $reason, $detail = $_.Exception.Message -split ':', 2
      if ($reason -cnotin @('helper_pipe_unreachable','helper_unreachable')) { throw }
      $remaining = 1000 * $seconds - $clock.ElapsedMilliseconds
      if ($remaining -le 0) { throw ('helper_start_timeout:Timed out waiting for FlyEnv helper health: ' + $detail) }
      Start-Sleep -Milliseconds ([Math]::Min($delay,[int]$remaining))
      $delay = [Math]::Min($delay * 2,2000)
    }
  }
}

# The task and bounded startup log are diagnostics only. Never use them as
# a substitute for the authenticated terminal reply or successful health RPC.
function Get-FlyEnvTaskDiagnostic {
  $config = $identity.Clone()
  $config.startIfStopped = $false
  $config.diagnosticsOnly = $true
  & ([ScriptBlock]::Create($plan.task))
}

function Get-FlyEnvDiagnostics {
  $details = @()
  try { $details += Get-FlyEnvTaskDiagnostic }
  catch {
    $problem = 'Error: ' + $_.Exception.Message
    $details += 'Task diagnostics unavailable: ' + $problem.Substring(0, [Math]::Min(512, $problem.Length))
  }
  try {
    $path = Join-Path $identity.instanceRoot 'startup.log'
    $file = Get-Item -LiteralPath $path -Force -ErrorAction Stop
    if (!$file.PSIsContainer -and !($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
      $log = [IO.File]::Open($path,'Open','Read','ReadWrite')
      try {
        $length = [int][Math]::Min([long]3072, $log.Length)
        $bytes = [byte[]]::new($length)
        $log.Position = $log.Length - $length
        $count = $log.Read($bytes,0,$length)
        $details += "Startup log ($path):`n" + [Text.Encoding]::UTF8.GetString($bytes,0,$count)
      } finally { $log.Dispose() }
    }
  } catch { }
  return $details -join "`n"
}

function Confirm-FlyEnvReady {
  try { Assert-FlyEnvHealth; return $false }
  catch {
    $reason = $_.Exception.Message
    if ($plan.operation -eq 'check') { throw }
    if ($reason -like 'helper_pipe_unreachable:*') {
      try {
        Assert-FlyEnvTask $true
        Wait-FlyEnvHealth 10
        return $false
      } catch { }
    }
    # The original business request stops here. Only a separate repair
    # request from Settings or the confirmed warning may actually install.
    if ($plan.operation -ne 'repair') {
      # ServerPath reports a failed directory recovery on a bad signature.
      # It must not request installation for this failure.
      if ($plan.operation -eq 'recoverHelper' -and $reason -like 'helper_signature_invalid:*') { throw }
      if ($reason -match '^helper_(key_missing|key_inaccessible|key_invalid|pipe_unreachable|signature_invalid|version_mismatch|health_invalid|acl_invalid|task_invalid|task_start_failed|start_timeout):') {
        throw ('helperUnavailable:' + $reason)
      }
      throw $reason
    }
  }
  try {
    Invoke-FlyEnvAction 'install'
    Wait-FlyEnvHealth 30
    return $true
  } catch {
    $reason = $_.Exception.Message
    if ($reason -like 'elevation_uac_cancelled:*') { throw }
    $diagnostic = $_.Exception.Data['FlyEnvInstallerDiagnostic']
    $parts = @($reason)
    try { $parts += Get-FlyEnvDiagnostics } catch { }
    if ($diagnostic) { $parts += $diagnostic }
    throw ($parts -join "`n")
  }
}


function Assert-FlyEnvPackagedHelper {
  if (![IO.File]::Exists($plan.primary) -and ![IO.File]::Exists($plan.backup)) {
    throw 'helper_binary_missing:Windows Helper binary missing'
  }
}
