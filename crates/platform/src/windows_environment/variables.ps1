# Matches EnvSyncLocal.WINDOWS_ENV_SCRIPT. Only this short-lived PowerShell
# process receives the expanded variables. No registry values are executed.
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$vars = @{}
foreach ($scope in @('Machine','User')) {
  foreach ($pair in [Environment]::GetEnvironmentVariables($scope).GetEnumerator()) {
    $vars[[string]$pair.Key] = [string]$pair.Value
  }
}
$machine = [string][Environment]::GetEnvironmentVariable('Path','Machine')
$user = [string][Environment]::GetEnvironmentVariable('Path','User')
$entries = ($machine.Split(';') + $user.Split(';')) | Where-Object { $_ } | Select-Object -Unique
foreach ($key in @($vars.Keys)) {
  [Environment]::SetEnvironmentVariable($key, $vars[$key], 'Process')
}
$vars.Path = $entries -join ';'
foreach ($key in @($vars.Keys)) {
  if ($vars[$key] -match '%[^%]+%') {
    $vars[$key] = [Environment]::ExpandEnvironmentVariables($vars[$key])
    [Environment]::SetEnvironmentVariable($key,$vars[$key],'Process')
  }
}
[Console]::Write((ConvertTo-Json -InputObject $vars -Compress))
