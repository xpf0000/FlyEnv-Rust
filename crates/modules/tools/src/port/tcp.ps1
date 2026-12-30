$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
function Get-FlyEnvTcpConnections([int]$port, [bool]$listeningOnly = $false) {
  try {
    if ($listeningOnly) {
      return @(Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction Stop)
    }
    return @(Get-NetTCPConnection -LocalPort $port -ErrorAction Stop)
  } catch {
    $errorId = [string]$_.FullyQualifiedErrorId
    if ($_.CategoryInfo.Category -eq [System.Management.Automation.ErrorCategory]::ObjectNotFound -and $errorId -like 'CmdletizationQuery_NotFound*,Get-NetTCPConnection*') {
      return @()
    }
    throw
  }
}
$global:FlyEnvPortPids = @(Get-FlyEnvTcpConnections #PORT# | Select-Object -ExpandProperty OwningProcess | Sort-Object -Unique)
ConvertTo-Json -InputObject $global:FlyEnvPortPids -Compress
