# WindowsHelperInstaller.ts · FlyEnv c39c72df, adapted for the native runner.
$ErrorActionPreference = 'Stop'
$env:PSModulePath = Join-Path $PSHOME 'Modules'
$pipe = New-Object IO.Pipes.NamedPipeClientStream('.', '#PIPE#', [IO.Pipes.PipeAccessRights]::ReadWrite, [IO.Pipes.PipeOptions]::None, [Security.Principal.TokenImpersonationLevel]::Identification, [IO.HandleInheritability]::None)
try {
  $pipe.Connect(10000)
} catch {
  try { $pipe.Dispose() } catch {}
  exit 73
}
$writer = New-Object IO.StreamWriter($pipe, (New-Object Text.UTF8Encoding($false)))
$writer.AutoFlush = $true
$reader = New-Object IO.StreamReader($pipe, (New-Object Text.UTF8Encoding($false)))
try {
  # Only an OS-authenticated connection receives READY; installation cannot start before that acknowledgement.
  $writer.WriteLine('#NONCE#')
  if ($reader.ReadLine() -cne 'READY') { throw 'Helper result pipe did not approve the connection' }
} catch { $reader.Dispose(); $writer.Dispose(); $pipe.Dispose(); exit 73 }
$consoleLog = New-Object IO.StringWriter
[Console]::SetOut($consoleLog)
[Console]::SetError($consoleLog)
$global:LASTEXITCODE = 1
$script:hostsResult = $null
$script:certificateResult = $null
$script:shellResult = $null
$output = ''
try {
  & {
#OPERATION#
  } *>&1 | ForEach-Object { $text = [string]$_ + [Environment]::NewLine; $room = 8000 - $output.Length; if ($room -gt 0) { $output += $text.Substring(0, [Math]::Min($room, $text.Length)) } }
} catch {
  $global:LASTEXITCODE = 1
  $consoleLog.WriteLine($_.Exception.Message)
} finally {
  $errors = $consoleLog.ToString()
  if ($errors.Length -gt 8000) { $errors = $errors.Substring($errors.Length - 8000) }
  try { $writer.WriteLine((@{ nonce='#NONCE#'; exitCode=[int]$global:LASTEXITCODE; stdout=$output; stderr=$errors; hosts=$script:hostsResult; certificate=$script:certificateResult; shell=$script:shellResult } | ConvertTo-Json -Depth 6 -Compress)) }
  finally { $reader.Dispose(); $writer.Dispose(); $pipe.Dispose(); $consoleLog.Dispose() }
}
exit $global:LASTEXITCODE
