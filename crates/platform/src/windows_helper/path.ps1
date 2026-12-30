# WindowsHelperFallback.buildSetSystemPathScript. The payload comes through
# the private pipe after the elevated child has authenticated. It is never code.
$ErrorActionPreference = 'Stop'
$environment = 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
function Assert-FlyEnvDirectory([object]$value) {
  if ($value -isnot [string] -or $value.Length -gt 4096 -or $value -notmatch '^(?:[A-Za-z]:\\|\\\\[^\\]+\\[^\\]+\\)' -or
      $value -match '[\x00-\x1f\x7f<>"|?*]|[. ](\\|$)' -or $value.Substring(2).Contains(':')) {
    throw 'Invalid Windows environment directory'
  }
}
if ($null -ne $pathPayload.aliasDir) {
  Assert-FlyEnvDirectory $pathPayload.aliasDir
  if ($pathPayload.aliasDir -inotmatch '\\alias$') { throw 'Invalid alias directory' }
  $registry = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($environment, $true)
  if ($null -eq $registry) { throw 'failed to write FLYENV_ALIAS' }
  try {
    $registry.SetValue('FLYENV_ALIAS',$pathPayload.aliasDir,[Microsoft.Win32.RegistryValueKind]::String)
  } finally { $registry.Dispose() }
  $global:LASTEXITCODE = 0
  return
}
$other = @{}
if ($null -ne $pathPayload.otherVars) {
  foreach ($property in $pathPayload.otherVars.PSObject.Properties) {
    if ($property.Name -cnotin @('JAVA_HOME','GRADLE_HOME','ERLANG_HOME') -or $other.Count) {
      throw 'Unexpected PATH companion variable'
    }
    Assert-FlyEnvDirectory $property.Value
    $other[$property.Name] = $property.Value
  }
}
if ($null -eq $pathPayload -or $pathPayload.paths -isnot [array] -or $pathPayload.expectedPath -isnot [string]) {
  throw 'Invalid Windows PATH request'
}
foreach ($entry in $pathPayload.paths) {
  if ($entry -isnot [string] -or $entry.Contains([char]0)) { throw 'Invalid Windows PATH entry' }
}
if ($pathPayload.expectedPath.Contains([char]0)) { throw 'Invalid Windows PATH snapshot' }
$value = [string]::Join(';', [string[]]$pathPayload.paths)
$registry = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($environment, $false)
if ($null -eq $registry) { throw 'failed to read system PATH' }
try {
  $current = $registry.GetValue('Path',$null,[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
} finally { $registry.Dispose() }
if ($null -eq $current -or ![String]::Equals([string]$current,$pathPayload.expectedPath,[StringComparison]::Ordinal)) {
  throw 'system_path_changed'
}
$registry = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($environment, $true)
if ($null -eq $registry) { throw 'failed to write system PATH' }
try {
  $registry.SetValue('Path',$value,[Microsoft.Win32.RegistryValueKind]::ExpandString)
  foreach ($entry in $other.GetEnumerator()) {
    $registry.SetValue($entry.Key,$entry.Value,[Microsoft.Win32.RegistryValueKind]::String)
  }
  $registry.SetValue('FLYENV_ENV_FLUSH','0',[Microsoft.Win32.RegistryValueKind]::String)
} finally { $registry.Dispose() }
$global:LASTEXITCODE = 0
