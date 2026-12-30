# The snapshot is unexpanded. A single read keeps the original empty
# segments and casing, including leading and trailing whitespace.
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$key = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey('SYSTEM\CurrentControlSet\Control\Session Manager\Environment')
try {
  [Console]::Write([string]$key.GetValue('Path','',[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames))
} finally { if ($key) { $key.Dispose() } }
