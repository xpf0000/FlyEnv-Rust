$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$env:PSModulePath = Join-Path $PSHOME 'Modules'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
. ([ScriptBlock]::Create($plan.health))
. ([ScriptBlock]::Create($plan.broker))

function Invoke-FlyEnvMaintenance {
  if ($plan.operation -eq 'shellLocal') {
    try {
      $script:shellResult = $null
      & ([ScriptBlock]::Create((New-FlyEnvOperation 'shell'))) | Out-Null
      return Confirm-FlyEnvShellResult $script:shellResult
    } catch {
      $e = $_.Exception
      $denied = $_.CategoryInfo.Category -eq 'PermissionDenied'
      while ($null -ne $e) {
        if ($e -is [UnauthorizedAccessException] -or $e -is [Security.SecurityException] -or (($e.HResult -band 65535) -eq 5)) { $denied = $true }
        $e = $e.InnerException
      }
      if ($denied) { throw ('windows_permission_denied:' + $_.Exception.Message) }
      throw
    }
  }
  if ($plan.operation -eq 'shellUac') { return Invoke-FlyEnvAction 'shell' }
  if ($plan.operation -in @('certificateLocal','certificateUac','certificateHelper')) {
    $byName = !$plan.certificateItem.install -and $null -eq $plan.certificateItem.fingerprint
    if ($plan.certificateItem.install -isnot [bool] -or (!$byName -and $plan.certificateItem.fingerprint -cnotmatch '\A[a-f0-9]{64}\z')) { throw 'Invalid site certificate parameters' }
    if ($plan.operation -eq 'certificateLocal') {
      if ($plan.certificateItem.install -and !$elevated) { throw 'windows_permission_denied:Administrator token required' }
      try {
        $script:certificateResult = $null
        & ([ScriptBlock]::Create((New-FlyEnvOperation 'certificate'))) | Out-Null
        return $script:certificateResult
      } catch {
        $e = $_.Exception
        while ($null -ne $e) {
          if ($e -is [UnauthorizedAccessException] -or $e -is [Security.SecurityException] -or (($e.HResult -band 65535) -eq 5)) { throw ('windows_permission_denied:' + $_.Exception.Message) }
          $e = $e.InnerException
        }
        throw
      }
    }
    if ($plan.operation -eq 'certificateUac') { return Invoke-FlyEnvAction 'certificate' }
  }
  if ($plan.operation -in @('pathLocal','pathUac','pathHelper')) {
    if ($plan.operation -eq 'pathLocal') {
      if (!$elevated) { throw 'windows_permission_denied:Administrator token required' }
      $pathPayload = $plan.systemPath
      & ([ScriptBlock]::Create($plan.pathWrite)) | Out-Null
      return $true
    }
    if ($plan.operation -eq 'pathUac') { Invoke-FlyEnvAction 'path'; return $true }
  }
  if ($plan.operation -in @('loginLocal','loginUac','loginHelper')) {
    if ($plan.loginItem.enabled -isnot [bool] -or !$plan.loginItem.executable) { throw 'Invalid login parameters' }
    if ($plan.operation -eq 'loginLocal') {
      try {
        $scriptText = New-FlyEnvOperation 'login'
        & ([ScriptBlock]::Create($scriptText)) | Out-Null
        return $true
      } catch {
        $e = $_.Exception
        $denied = $_.CategoryInfo.Category -eq 'PermissionDenied'
        while ($null -ne $e) {
          if ($e -is [UnauthorizedAccessException] -or $e -is [Security.SecurityException] -or (($e.HResult -band 65535) -eq 5)) { $denied = $true }
          $e = $e.InnerException
        }
        if ($denied) { throw ('windows_permission_denied:' + $_.Exception.Message) }
        throw
      }
    }
    if ($plan.operation -eq 'loginUac') { Invoke-FlyEnvAction 'login'; return $true }
  }
  if ($plan.operation -in @('hostsUac','hostsHelper','hostsExit')) {
    if ($plan.hosts.method -notin @('readFileByRoot','writeFileByRoot','writeBufferBase64ByRoot')) { throw 'Invalid hosts operation' }
    if ($plan.operation -eq 'hostsUac') { return Invoke-FlyEnvAction 'hosts' }
    if ($plan.operation -eq 'hostsExit') {
      Assert-FlyEnvPackagedHelper
      Assert-FlyEnvHealth
      return Invoke-FlyEnvRpc $plan.hosts.method
    }
  }
  if ($plan.operation -in @('recoverUac','recoverHelper')) {
    $local = [Environment]::GetFolderPath('LocalApplicationData')
    if (!$local -or ![String]::Equals((Join-Path $local 'FlyEnv-Native-PoC'), $plan.root, [StringComparison]::OrdinalIgnoreCase)) {
      throw 'helper_execution_failed:Unexpected FlyEnv data directory'
    }
  }
  if ($plan.operation -eq 'disable') {
    try { $null = [IO.File]::GetAttributes($identity.instanceRoot) }
    catch [IO.FileNotFoundException] { return $false }
    catch [IO.DirectoryNotFoundException] { return $false }
    catch [UnauthorizedAccessException] { }
    Invoke-FlyEnvAction 'disable'
    return $true
  }
  if ($plan.operation -eq 'recoverUac') {
    Invoke-FlyEnvAction 'recover'
    return $true
  }
  if ($plan.operation -notin @('repair','check','recoverHelper','hostsHelper','loginHelper','pathHelper','certificateHelper','shellHelper')) { throw 'Invalid maintenance operation' }
  Assert-FlyEnvPackagedHelper
  $installed = Confirm-FlyEnvReady
  if ($plan.operation -eq 'shellHelper') { return Invoke-FlyEnvRpc 'installFlyEnvPowerShellIntegration' }
  if ($plan.operation -eq 'certificateHelper') {
    if ($plan.certificateItem.install) { return Invoke-FlyEnvRpc 'sslAddTrustedCert' }
    return Invoke-FlyEnvRpc 'sslFindCertificate'
  }
  if ($plan.operation -eq 'pathHelper') {
    if ($null -ne $plan.systemPath.aliasDir) { return Invoke-FlyEnvRpc 'setSystemEnv' }
    return Invoke-FlyEnvRpc 'setSystemPath'
  }
  if ($plan.operation -eq 'loginHelper') {
    $success = Invoke-FlyEnvRpc 'setAutoStartWin'
    if ($success -isnot [bool] -or !$success) { throw 'helperUncertain:No confirmed login task result' }
    return $true
  }
  if ($plan.operation -eq 'hostsHelper') { return Invoke-FlyEnvRpc $plan.hosts.method }
  if ($plan.operation -eq 'recoverHelper') {
    $success = Invoke-FlyEnvRpc 'ensureFlyEnvDataDirectory'
    if ($success -isnot [bool] -or !$success) { throw 'helperUncertain:No confirmed directory recovery result' }
  }
  return $installed
}

try {
  $identity = Get-FlyEnvIdentity
  $elevated = [Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
  $changed = Invoke-FlyEnvMaintenance
  if ($null -ne $plan.hosts) {
    if ($changed -isnot [string]) { throw 'helperUncertain:No confirmed hosts result' }
    [Console]::WriteLine((@{ success=$true; data=$changed } | ConvertTo-Json -Compress))
    return
  }
  if ($changed -isnot [bool]) { throw 'elevation_status_timeout:Missing Helper result' }
  [Console]::WriteLine((@{ success=$true; changed=$changed } | ConvertTo-Json -Compress))
} catch {
  $message = $_.Exception.Message
  if ($message.Length -gt 4096) { $message = $message.Substring(0,4096) }
  [Console]::WriteLine((@{ success=$false; message=$message } | ConvertTo-Json -Compress))
}
