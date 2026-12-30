$ErrorActionPreference = 'Stop'
$system = [Environment]::SystemDirectory
try {
  $exe = [IO.Path]::Combine($system,'rundll32.exe')
  $cpl = [IO.Path]::Combine($system,'sysdm.cpl')
  Start-Process -FilePath $exe -ArgumentList ('"' + $cpl + '",EditEnvironmentVariables') -Verb RunAs
} catch {
  Start-Process -FilePath ([IO.Path]::Combine($system,'SystemPropertiesAdvanced.exe')) -Verb RunAs
}
