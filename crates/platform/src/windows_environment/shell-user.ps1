# Runs as the original desktop user. This part never goes through elevation.
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$warning = ''
if ($env:FLYENV_SHELL_POLICY -eq 'repair') {
  try {
    if ((Get-ExecutionPolicy -Scope CurrentUser) -eq 'Restricted') {
      Set-ExecutionPolicy RemoteSigned -Scope CurrentUser -Force
    }
  } catch {
    $warning = 'PowerShell execution policy repair failed: ' + $_.Exception.Message
  }
}
[Console]::Write((@{
  documents=[Environment]::GetFolderPath('MyDocuments','DoNotVerify')
  home=[Environment]::GetFolderPath('UserProfile','DoNotVerify')
  warning=$warning
} | ConvertTo-Json -Compress))
