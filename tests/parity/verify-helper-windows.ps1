# Cross-platform contract checks. No task registration, privileges or real helper installation.
$ErrorActionPreference = 'Stop'
$dir = Join-Path $PSScriptRoot '../../crates/platform/src/windows_helper'
$plan = @{
  primary='C:\Program Files\FlyEnv\helper\flyenv-helper.exe'; backup='C:\Program Files\FlyEnv\helper\flyenv-helper-backup.exe'
  root="C:\Users\Owner's 工作区\FlyEnv-Native-PoC"; version=52
}
foreach ($file in Get-ChildItem $dir -Filter '*.ps1') {
  $errors = $null
  $null = [System.Management.Automation.Language.Parser]::ParseFile($file.FullName,[ref]$null,[ref]$errors)
  if ($errors) { throw "$file $errors" }
  $plan[$file.BaseName] = [IO.File]::ReadAllText($file.FullName)
}
foreach ($folder in @('../windows_environment','../../../modules/tools/src/windows_env','../../../modules/tools/src/port')) {
  foreach ($file in Get-ChildItem (Join-Path $dir $folder) -Filter '*.ps1') {
    $errors=$null
    $scriptBody=[IO.File]::ReadAllText($file.FullName).Replace('#PORT#','8133')
    $null=[System.Management.Automation.Language.Parser]::ParseInput($scriptBody,[ref]$null,[ref]$errors)
    if ($errors) { throw "$file $errors" }
  }
}
Add-Type -Path (Join-Path $dir 'ActionPipe.cs')
$plan.hostsSource = [IO.File]::ReadAllText((Join-Path $dir 'HostsFile.cs'))
Add-Type -TypeDefinition $plan.hostsSource
$invalid = $false
try { [FlyEnvWindowsHosts]::Execute('other','hosts-v1','') } catch { $invalid = $_.Exception.Message -match 'Invalid hosts operation' }
if (!$invalid) { throw 'Unexpected hosts operation accepted' }
foreach ($sample in @(
  @('app\defaults.ini','selected-text',$false,$true),
  @('app\a.png','selected-image',$true,$true),
  @('Tools\a.png','selected-image',$true,$false),
  @('app\x\..\a.png','selected-image',$true,$false),
  @('app\a.png:extra','selected-image',$true,$false),
  @('app\x.ico','selected-image',$true,$false),
  @('app\a.ini','selected-text',$true,$false),
  @('app\a.png','selected-image',$false,$false)
)) {
  if ([FlyEnvWindowsHosts]::PickedDocument($sample[0],$sample[1],$sample[2]) -ne $sample[3]) {
    throw "Invalid picker path decision $($sample[0])"
  }
}
$renamePath='C:\FlyEnv-Native-PoC\app\预览-📷.png'
$rename=[FlyEnvWindowsHosts]::PreviewRenameInfo($renamePath)
$offset=2*[IntPtr]::Size
$len=[BitConverter]::ToInt32($rename,$offset)
if (($rename[0..($offset-1)] -ne 0).Count -ne 0 -or
    $rename.Length -ne ($offset+4+$len+2) -or [BitConverter]::ToUInt16($rename,$offset+4+$len) -ne 0 -or
    [Text.Encoding]::Unicode.GetString($rename,$offset+4,$len) -cne $renamePath) {
  throw 'Preview rename would replace or redirect the chosen target'
}
$png = [byte[]]@(137,80,78,71,13,10,26,10,0,0,0,0)
if (![FlyEnvWindowsHosts]::PreviewHeader('image.png',$png) -or [FlyEnvWindowsHosts]::PreviewHeader('image.jpg',$png)) {
  throw 'Preview header ignored'
}
foreach ($shape in @(
  @('php\8.4\php.ini','php-ini',$true,$true),
  @('php\8.4\php.ini.default','php-default',$false,$true),
  @('php\8.4\php.ini.default','php-default',$true,$false),
  @('php\8.4\var\log\php.log','php-error',$true,$true),
  @('php\8.4\log\php.log','php-error',$true,$false),
  @('php\..\config\php.ini','php-ini',$false,$false),
  @('php\bad:\php.ini','php-ini',$true,$false),
  @('php\con\php.ini','php-ini',$true,$false),
  @('php\8.4\php-cgi.exe','php-ini',$true,$false),
  @('php.ini','php-ini',$true,$false)
)) {
  if ([FlyEnvWindowsHosts]::PhpDocument($shape[0],$shape[1],$shape[2]) -ne $shape[3]) {
    throw "Invalid PHP document decision $($shape[0])"
  }
}
foreach ($shape in @(
  @('profiles\tomcat10\conf\server.xml','tomcat-xml',$true,$true),
  @('profiles\tomcat8\conf\web.xml','tomcat-xml',$false,$true),
  @('profiles\tomcat10\conf\server.xml.default','tomcat-default',$false,$true),
  @('profiles\tomcat10\conf\web.xml.default','tomcat-default',$true,$false),
  @('profiles\tomcat10\conf\web.xml.default','tomcat-xml',$true,$false),
  @('profiles\tomcat10\conf\server.xml:ads','tomcat-xml',$true,$false),
  @('profiles\tomcat10x\conf\server.xml','tomcat-xml',$false,$false),
  @('profiles\tomcat10\logs\catalina.2024-02-29.log','tomcat-console',$true,$true),
  @('profiles\tomcat10\logs\catalina.2025-02-29.log','tomcat-console',$false,$false),
  @('profiles\tomcat10\logs\catalina.out','tomcat-console',$true,$false),
  @('site-logs\123\a-b.test-tomcat_access_log.log','tomcat-site-log',$true,$true),
  @('site-logs\123\a.test-tomcat_access_log.2026-12-28.log','tomcat-site-log',$false,$true),
  @('site-logs\123\a.test-tomcat_access_log.2026-12-28.log','tomcat-console',$true,$false),
  @('site-logs\123\a.test-tomcat_access_log.2026-13-28.log','tomcat-site-log',$true,$false),
  @('site-logs\123\a.test-tomcat_access_log.log ','tomcat-site-log',$true,$false),
  @('site-logs\custom\a.test-tomcat_access_log.log','tomcat-site-log',$true,$false),
  @('site-logs\123\a.test-tomcat_access_log.log.exe','tomcat-site-log',$true,$false),
  @('..\profiles\tomcat10\conf\server.xml','tomcat-xml',$true,$false)
)) {
  if ([FlyEnvWindowsHosts]::TomcatDocument($shape[0],$shape[1],$shape[2]) -ne $shape[3]) {
    throw "Invalid Tomcat document decision $($shape[0])"
  }
}
$php = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString())
try {
  foreach ($folder in @('other','sbin','bin','.')) {
    $base = Join-Path $php $folder
    [void][IO.Directory]::CreateDirectory($base)
    $cgi = Join-Path $base 'php-cgi.exe'
    [IO.File]::WriteAllText($cgi,'')
    if ([FlyEnvWindowsHosts]::PhpInstalled($php) -ne ($folder -ne 'other')) {
      throw "Incorrect CGI layout $folder"
    }
    [IO.File]::Delete($cgi)
  }
  $nested = [IO.Path]::Combine($php,'bin','x64')
  [void][IO.Directory]::CreateDirectory($nested)
  [IO.File]::WriteAllText((Join-Path $nested 'php-cgi.exe'),'')
  if (![FlyEnvWindowsHosts]::SelectedCgi($php,'bin\x64\php-cgi.exe')) { throw 'Nested CGI was not recognized' }
  foreach ($bad in @('other\x64\php-cgi.exe','bin\..\bin\x64\php-cgi.exe','bin\x64\php.exe','bin\x64\php-cgi.exe:s')) {
    if ([FlyEnvWindowsHosts]::SelectedCgi($php,$bad)) { throw 'Unscoped nested CGI' }
  }
} finally { if ([IO.Directory]::Exists($php)) { [IO.Directory]::Delete($php,$true) } }
. ([ScriptBlock]::Create($plan.broker))
. ([ScriptBlock]::Create($plan.health))
$identity = @{
  account='WORK\User'; sid='S-1-5-21-987-654-123-1001'; instanceId='a' * 32
  executable='C:\ProgramData\FlyEnv\Helper\users\example\bin\flyenv-helper.exe'
}
# Use distinct desktop and administrator accounts. The child receives
# neither its own folder nor a root supplied by the document payload.
function Get-FlyEnvDesktopLocal { return "C:\Users\Owner's 工作区" }
$plan.hosts = @{role='tomcat-xml';local='C:\Users\Administrator\AppData\Local'}
$binding=New-FlyEnvDesktopBinding $false
if ($binding -notmatch "FromBase64String\('([A-Za-z0-9+/=]+)'\)") { throw 'Missing desktop owner' }
$desktop = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($Matches[1])) | ConvertFrom-Json
if ($desktop.local -cne (Get-FlyEnvDesktopLocal) -or $desktop.sid -cne $identity.sid -or $desktop.broker -ne $PID -or
    $binding -notmatch 'GetNamedPipeServerProcessId' -or $binding.Contains($plan.hosts.local)) { throw 'Wrong desktop owner' }
$source = [regex]::Match($binding, "-MemberDefinition '([^']+)'").Groups[1].Value
Add-Type -Namespace FlyEnv -Name DesktopPipe -MemberDefinition $source
$check = $binding.Substring($binding.IndexOf('  [uint32]'))
$check = $check.Replace('[FlyEnv.DesktopPipe]::GetNamedPipeServerProcessId($pipe.SafePipeHandle.DangerousGetHandle(),[ref]$server)', '(Get-TestServerId ([ref]$server))')
function Get-TestServerId([ref]$serverPid) { $serverPid.Value=$reported;return $ok }
foreach ($case in @(@($PID,$true,$true),@(($PID+1),$true,$false),@(0,$true,$false),@($PID,$false,$false))) {
  $reported,$ok,$want=$case
  $accepted=$true
  try { & ([ScriptBlock]::Create($check)) } catch { $accepted=$false }
  if ($accepted -ne $want) { throw 'Incorrect desktop pipe identity check' }
}
if ([Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT) {
  $name = 'FlyEnv.Owner.' + [Guid]::NewGuid().ToString('N')
  $parent = [IO.Pipes.NamedPipeServerStream]::new($name,[IO.Pipes.PipeDirection]::InOut,1,
      [IO.Pipes.PipeTransmissionMode]::Byte,[IO.Pipes.PipeOptions]::Asynchronous)
  $pipe = [IO.Pipes.NamedPipeClientStream]::new('.', $name, [IO.Pipes.PipeDirection]::InOut)
  try {
    $connected = $parent.WaitForConnectionAsync()
    $pipe.Connect(1000)
    if (!$connected.Wait(1000)) { throw 'Desktop test pipe did not connect' }
    & ([ScriptBlock]::Create($binding.Substring($binding.IndexOf('  [uint32]'))))
  } finally { $pipe.Dispose();$parent.Dispose() }
}
if ((New-FlyEnvDesktopBinding $true).Contains('GetNamedPipeServerProcessId')) { throw 'Local data action would require RunAs' }
$savedRoot=$plan.root
$plan.root='C:\Users\Administrator\AppData\Local\FlyEnv-Native-PoC'
$rejected=$false
try { $null = New-FlyEnvDesktopBinding $false } catch { $rejected=$true }
if (!$rejected) { throw 'Administrator directory was accepted as the desktop root' }
$plan.root=$savedRoot
Write-Output 'Desktop LocalAppData frozen before alternate-account UAC, wrong broker and directory refused'
$plan.loginItem = @{enabled=$true;executable="C:\Program Files\测试\FlyEnv.exe"}
$plan.certificateItem=@{install=$true;directory='C:\FlyEnv\hosts\certificates\authority';fingerprint='a'*64}
& (Join-Path $PSScriptRoot 'verify-helper-certificate.ps1') $plan.certificate
$plan.shellSource=$plan['fly-env']
$plan.shellItem=@{ script='C:\FlyEnv\bin\flyenv.ps1'; documents='D:\Docs'; windows='D:\Docs\WindowsPowerShell\Microsoft.PowerShell_profile.ps1';pwsh='D:\Docs\PowerShell\Profile.ps1' }
& (Join-Path $PSScriptRoot 'verify-helper-shell.ps1') $plan
$plan.pathWrite=$plan.path
$plan.systemPath=@{paths=@('','%Home%\工具','relative','A&B','');expectedPath=';A;  ;'}
foreach ($action in @('install','disable','recover','hosts','login','path','certificate','shell')) {
  $payload = New-FlyEnvOperation $action
  if ($action -in @('hosts','certificate') -and (!$payload.Contains('GetNamedPipeServerProcessId') -or !$payload.Contains('$desktop.local'))) {
    throw 'Missing desktop-bound operation'
  }
  if ($payload -match '#(IDENTITY|STOP_HELPER_PROCESSES|INSTALL_CONFIG|TARGET|RECOVERY|LOGIN|CERTIFICATE|SHELL)#' -or $payload.Contains($plan.root)) { throw 'Unbound template or unescaped input' }
  $child = $plan.child.Replace('#PIPE#','FlyEnv.Install.test').Replace('#NONCE#','test').Replace('#OPERATION#',$payload)
  $null = [ScriptBlock]::Create($child)
  $cmd = New-FlyEnvArguments $child
  if ($cmd.Length -gt 30000 -or $cmd.Contains($plan.root)) { throw 'Invalid elevation command' }
  if ($cmd -notmatch "FromBase64String\('([A-Za-z0-9+/=]+)'\)") { throw 'Invalid encoded data' }
  $gzip = [IO.Compression.GZipStream]::new([IO.MemoryStream]::new([Convert]::FromBase64String($Matches[1])),[IO.Compression.CompressionMode]::Decompress)
  $reader = [IO.StreamReader]::new($gzip)
  try { if ($reader.ReadToEnd() -cne $child) { throw 'Child code did not round trip' } } finally { $reader.Dispose() }
  Write-Output "$action compiled and round tripped ($($cmd.Length) characters)"
}
function Get-FlyEnvKey { return ,([byte[]]::new(32)) }

# Run the real compare-and-set code with an in-memory RegistryKey only.
& {
  $pathPayload = $plan.systemPath
  $record = @{value = $pathPayload.expectedPath; writes=@(); modes=@()}
  $read = [pscustomobject]@{}
  $read | Add-Member ScriptMethod GetValue { param($key,$default,$options)
    if ($key -cne 'Path' -or $options -ne [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames) { throw 'Expanded PATH' }
    return $record.value
  }
  $read | Add-Member ScriptMethod SetValue {param($key,$value,$kind)
    $record.writes += @(($key+'='+$value+':'+$kind))
  }
  $read | Add-Member ScriptMethod Dispose {}
  $store = [pscustomobject]@{}
  $store | Add-Member ScriptMethod OpenSubKey {param($key,$write)
    if ($key -cne 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment') { throw 'Wrong key' }
    $record.modes += $write
    return $read
  }
  $body = $plan.pathWrite.Replace('[Microsoft.Win32.Registry]::LocalMachine.', '$store.')
  if ($body -match '::LocalMachine|New-ItemProperty|Set-ItemProperty') { throw 'No system writes in the fixture' }
  $code = [ScriptBlock]::Create($body)
  & $code
  if (($record.writes -join '|') -cne 'Path=;%Home%\工具;relative;A&B;:ExpandString|FLYENV_ENV_FLUSH=0:String') { throw 'Unexpected PATH commit' }
  if (($record.modes -join '|') -cne 'False|True') { throw 'Missing read before write' }
  $record.value=';a;  ;'
  $record.writes=@()
  $record.modes=@()
  try { & $code; throw 'External PATH edit overwritten' } catch { if ($_.Exception.Message -cne 'system_path_changed') { throw } }
  if ($record.writes.Count -or ($record.modes -join '|') -cne 'False') { throw 'PATH changed on conflict' }
  $record.value=$plan.systemPath.expectedPath
  foreach ($key in @('JAVA_HOME','GRADLE_HOME','ERLANG_HOME')) {
    $record.writes=@()
    $pathPayload=[pscustomobject]@{paths=@('','B');expectedPath=$record.value;otherVars=[pscustomobject]@{$key='C:\FlyEnv\env\Java'}}
    & $code
    if (($record.writes -join '|') -cne ('Path=;B:ExpandString|'+$key+'=C:\FlyEnv\env\Java:String|FLYENV_ENV_FLUSH=0:String')) { throw 'Wrong companion key or type' }
  }
  $record.writes=@()
  foreach ($bad in @(@{PATH='C:\escape'},@{JAVA_HOME='D:\..\escape'},@{GRADLE_HOME='relative'},@{FLYENV_ALIAS='C:\alias'})) {
    $pathPayload.otherVars=[pscustomobject]$bad
    try { & $code; throw 'Invalid companion accepted' } catch { if ($_.Exception.Message -notmatch 'Unexpected PATH companion|Invalid Windows environment directory') {throw} }
    if ($record.writes.Count) {throw 'Invalid companion side effect'}
  }
  $pathPayload=@{aliasDir='C:\FlyEnv\alias'}
  & $code
  if (($record.writes -join '|') -cne 'FLYENV_ALIAS=C:\FlyEnv\alias:String') { throw 'Wrong alias key' }

}
Write-Output 'Windows PATH protected snapshot, empty entries and external-change conflict passed'

# Exercise the actual named-pipe, canonical JSON, HMAC and bounded reply reader.
# This disposable endpoint has no operating system permissions or real key.
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.IO.Pipes;
using System.Threading.Tasks;
using System.Text.RegularExpressions;
public static class FlyEnvTestPipe {
 public static Task<string> Serve(string name, string reply) {
  var pipe = new NamedPipeServerStream(name, PipeDirection.InOut,1,PipeTransmissionMode.Byte,PipeOptions.Asynchronous);
  return Task.Run(async delegate {
   using (pipe) {
    await pipe.WaitForConnectionAsync();
    byte[] bytes = new byte[65536];
    int size = await pipe.ReadAsync(bytes,0,bytes.Length);
    var frame = Encoding.UTF8.GetString(bytes,0,size);
    var match = Regex.Match(frame,"\"key\":\"([0-9a-f-]+)\"");
    if (reply.Length > 0) {
      byte[] data = Encoding.UTF8.GetBytes(reply.Replace("REQUEST",match.Groups[1].Value));
      await pipe.WriteAsync(data,0,data.Length);
    }
    return frame;
   }
  });
 }
}
'@
$hostsSample = "127.0.0.1 example.test" + [char]13 + [char]10 + "# <&> 中文 工作区"
$witness = ('1' * 24) + '.' + ('b' * 64)
$plan.hosts = @{ expected=$witness;data=[Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($hostsSample)) }
$identity.pipeName = 'FH.' + [Guid]::NewGuid().ToString('N').Substring(0,16)
foreach ($case in @(
  @('version','{"key":"REQUEST","code":0,"data":52}', 'ok'),
  @('ensureFlyEnvDataDirectory','{"key":"REQUEST","code":0,"data":true}', 'ok'),
  @('installFlyEnvPowerShellIntegration','{"key":"REQUEST","code":0,"data":{"scriptState":"updated","profiles":[{"edition":"windows-powershell","path":"D:\\Docs\\WindowsPowerShell\\Microsoft.PowerShell_profile.ps1","state":"unchanged"},{"edition":"pwsh","path":"D:\\Docs\\PowerShell\\Profile.ps1","state":"updated"}]}}','ok'),
  @('installFlyEnvPowerShellIntegration','{"key":"REQUEST","code":0,"data":{"scriptState":"unchanged","profiles":[]}}','helperUncertain'),
  @('installFlyEnvPowerShellIntegration','{"key":"REQUEST","code":0,"data":true}','helperUncertain'),
  @('installFlyEnvPowerShellIntegration','{"key":"REQUEST","code":1,"msg":"Rejected"}','helper_execution_failed'),
  @('installFlyEnvPowerShellIntegration','','helperUncertain'),
  @('setAutoStartWin','{"key":"REQUEST","code":0,"data":true}', 'ok'),
  @('setAutoStartWin','{"key":"REQUEST","code":0,"data":false}', 'helperUncertain'),
  @('setAutoStartWin','{"key":"REQUEST","code":0,"data":"true"}', 'helperUncertain'),
  @('setAutoStartWin','{"key":"REQUEST","code":1,"msg":"Rejected"}', 'helper_execution_failed'),
  @('setAutoStartWin','', 'helperUncertain'),
  @('setSystemPath','{"key":"REQUEST","code":0,"data":true}','ok'),
  @('setSystemPath','{"key":"REQUEST","code":1,"msg":"system_path_changed"}','helper_execution_failed'),
  @('setSystemPath','{"key":"REQUEST","code":0,"data":false}','helperUncertain'),
  @('setSystemPath','','helperUncertain'),
  @('setSystemPath','{"key":"REQUEST","code":0,"data":true}','ok','JAVA_HOME'),
  @('setSystemEnv','{"key":"REQUEST","code":0,"data":true}','ok'),
  @('sslFindCertificate','{"key":"REQUEST","code":1,"msg":"unsupported operating system for sslFindCertificate"}','helper_execution_failed','by-name'),
  @('sslFindCertificate','{"key":"REQUEST","code":0,"data":true}','ok'),
  @('sslFindCertificate','{"key":"REQUEST","code":0,"data":false}','ok'),
  @('sslFindCertificate','{"key":"REQUEST","code":0,"data":"false"}','helperUncertain'),
  @('sslFindCertificate','{"key":"REQUEST","code":1,"msg":"query failed"}','helper_execution_failed'),
  @('sslAddTrustedCert','{"key":"REQUEST","code":0,"data":true}','ok'),
  @('sslAddTrustedCert','{"key":"REQUEST","code":0,"data":false}','helperUncertain'),
  @('sslAddTrustedCert','','helperUncertain'),
  @('setSystemEnv','{"key":"REQUEST","code":0,"data":false}','helperUncertain'),
  @('ensureFlyEnvDataDirectory','{"key":"REQUEST","code":0}', 'helperUncertain'),
  @('ensureFlyEnvDataDirectory','{"key":"REQUEST","code":0,"data":[true]}', 'helperUncertain'),
  @('health','{"key":"REQUEST","code":1,"msg":"Allow-roots invalid"}','helper_health_invalid'),
  @('health','{"key":"REQUEST","code":1,"msg":"Invalid SIGNATURE"}','helper_signature_invalid'),
  @('version','{"key":"REQUEST","code":1,"msg":"Missing allowed roots"}','helper_acl_invalid'),
  @('version','{"key":"wrong","code":0,"data":52}','helper_execution_failed'),
  @('writeFileByRoot','{"key":"REQUEST","code":0,"data":"invalid"}','helperUncertain'),
  @('ensureFlyEnvDataDirectory','{"key":"wrong","code":0,"data":true}', 'helperUncertain'),
  @('ensureFlyEnvDataDirectory','', 'helperUncertain'),
  @('health','{"key":"REQUEST","code":1,"msg":"invalid signature"}','helper_signature_invalid'),
  @('readFileByRoot','{"key":"REQUEST","code":0,"data":"identity.content"}','ok'),
  @('writeFileByRoot','{"key":"REQUEST","code":0,"data":"changed"}','ok'),
  @('writeFileByRoot','', 'helperUncertain'),
  @('readFileByRoot','{"key":"REQUEST","code":0,"data":"0123456789abcdef12345678.YQ=="}','ok','php'),
  @('writeFileByRoot','{"key":"REQUEST","code":0,"data":"unchanged"}','ok','php'),
  @('writeFileByRoot','{"key":"REQUEST","code":0,"data":true}','helperUncertain','php'),
  @('writeFileByRoot','','helperUncertain','php'),
  @('readFileByRoot','{"key":"REQUEST","code":0,"data":"0123456789abcdef12345678.YQ=="}','ok','tomcat'),
  @('writeFileByRoot','{"key":"REQUEST","code":0,"data":"changed"}','ok','tomcat'),
  @('writeFileByRoot','{"key":"REQUEST","code":0,"data":true}','helperUncertain','tomcat'),
  @('writeFileByRoot','','helperUncertain','tomcat'),
  @('readFileByRoot','{"key":"REQUEST","code":0,"data":"0123456789abcdef12345678.5Lit5paH"}','ok','selected-text'),
  @('writeBufferBase64ByRoot','{"key":"REQUEST","code":0,"data":"changed"}','ok','selected-image'),
  @('writeBufferBase64ByRoot','{"key":"REQUEST","code":0,"data":true}','helperUncertain','selected-image'),
  @('writeBufferBase64ByRoot','','helperUncertain','selected-image'),
  @('health','', 'helper_pipe_unreachable')
)) {
  $plan.certificateItem.fingerprint=if ($case[3] -eq 'by-name') {$null} else {'a'*64}
  if ($case[3] -eq 'php') {
    $plan.hosts.launcher = 'bin\x64\php-cgi.exe'
    $plan.hosts.role = 'php-ini'
    $plan.hosts.path = 'C:\FlyEnv-Native-PoC\app\php\8.4\php.ini'
  } else {
    $plan.hosts.Remove('launcher')
    $plan.hosts.Remove('role')
    $plan.hosts.Remove('path')
  }
  if ($case[3] -eq 'tomcat') {
    $plan.hosts.role = 'tomcat-xml'
    $plan.hosts.path = 'C:\FlyEnv-Native-PoC\tomcat\profiles\tomcat10\conf\web.xml'
  }
  if ($case[3] -in @('selected-text','selected-image')) {
    $plan.hosts.role=$case[3]
    $plan.hosts.path=if ($case[3] -eq 'selected-text') { 'C:\FlyEnv-Native-PoC\app\待选.ini' } else { 'C:\FlyEnv-Native-PoC\app\预览.png' }
    $plan.hosts.expected=('1' * 24) + '.' + ('2' * 32)
    if ($case[3] -eq 'selected-image') {
      if ($case[2] -eq 'ok') { $plan.hosts.expected='create.'+('3'*24) }
      $plan.hosts.data=[Convert]::ToBase64String($png)
    }
  }
  $plan.systemPath.otherVars=[pscustomobject]@{}
  if ($case[3] -eq 'JAVA_HOME') { $plan.systemPath.otherVars=[pscustomobject]@{JAVA_HOME='C:\FlyEnv\env\java'} }
  if ($case[0] -eq 'setSystemEnv') { $plan.systemPath.aliasDir='C:\FlyEnv\alias' }
  $task = [FlyEnvTestPipe]::Serve($identity.pipeName, $case[1])
  $reply = $null
  $outcome = 'ok'
  try { $reply = Invoke-FlyEnvRpc $case[0] } catch {
    $outcome = $_.Exception.Message.Split(':')[0]
    if ($outcome -ne $case[2]) { throw }
  }
  if ($outcome -ne $case[2]) { throw "Incorrect result $outcome" }
  if (!$task.Wait(10000)) { throw 'No pipe request' }
  $frame=$task.Result | ConvertFrom-Json
  if ($frame.function -cne $case[0] -or $frame.clientPid -ne $PID -or !$frame.nonce) { throw 'Unexpected RPC identity' }
  $business = $frame.function -eq 'ensureFlyEnvDataDirectory'
  if ($case[3] -eq 'by-name') {
    if ($frame.module -cne 'host' -or $frame.args.Count -ne 1 -or $frame.args[0] -cne $plan.certificateItem.directory) {throw 'Changed legacy certificate lookup'}
    $argJson='["C:\\FlyEnv\\hosts\\certificates\\authority"]'
  } elseif ($frame.function -in @('sslFindCertificate','sslAddTrustedCert')) {
    $name=if ($frame.function -eq 'sslFindCertificate') {'FlyEnv-Root-CA'} else {'FlyEnv-Root-CA.crt'}
    if ($frame.module -cne 'host' -or $frame.args.Count -ne 3 -or $frame.args[0] -cne $plan.certificateItem.directory -or $frame.args[1] -cne $name -or $frame.args[2] -cne $plan.certificateItem.fingerprint) {throw 'Changed certificate RPC'}
    $argJson='["C:\\FlyEnv\\hosts\\certificates\\authority","'+$name+'","'+$plan.certificateItem.fingerprint+'"]'
  } elseif ($frame.function -eq 'installFlyEnvPowerShellIntegration') {
    if ($frame.module -cne 'tools' -or $frame.args.Count -ne 1) { throw 'Changed shell request' }
    $body=[Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($plan.shellSource))
    $argJson='[{"profiles":[{"edition":"windows-powershell","path":"D:\\Docs\\WindowsPowerShell\\Microsoft.PowerShell_profile.ps1"},{"edition":"pwsh","path":"D:\\Docs\\PowerShell\\Profile.ps1"}],"scriptBase64":"'+$body+'","scriptPath":"C:\\FlyEnv\\bin\\flyenv.ps1"}]'
  } elseif ($frame.function -eq 'setAutoStartWin') {
    if ($frame.module -cne 'tools' -or $frame.args.Count -ne 3 -or $frame.args[0] -isnot [bool] -or !$frame.args[0] -or $frame.args[1] -cne 'FlyEnvStartup' -or $frame.args[2] -cne $plan.loginItem.executable) { throw 'Invalid interactive login task' }
    $argJson = '[true,"FlyEnvStartup","C:\\Program Files\\测试\\FlyEnv.exe"]'
  } elseif ($frame.function -eq 'setSystemPath') {
    if ($frame.module -cne 'tools' -or $frame.args.Count -ne 3 -or $frame.args[0].Count -ne 5 -or $frame.args[2] -cne ';A;  ;') {throw 'Invalid Windows PATH update'}
    $argJson = '[["","%Home%\\工具","relative","A\u0026B",""],{},";A;  ;"]'
    if ($case[3] -eq 'JAVA_HOME') { $argJson=$argJson.Replace('{}','{"JAVA_HOME":"C:\\FlyEnv\\env\\java"}') }
  } elseif ($frame.function -eq 'setSystemEnv') {
    if ($frame.module -cne 'tools' -or $frame.args.Count -ne 2 -or $frame.args[0] -cne 'FLYENV_ALIAS' -or $frame.args[1] -cne 'C:\FlyEnv\alias') {throw 'Invalid alias arguments'}
    $argJson='["FLYENV_ALIAS","C:\\FlyEnv\\alias"]'
  } elseif ($business) {
    if ($frame.module -cne 'tools' -or $frame.args.Count -ne 1 -or $frame.args[0] -cne $plan.root) { throw 'Unexpected recovery arguments' }
    $argJson = '["C:\\Users\\Owner''s 工作区\\FlyEnv-Native-PoC"]'
  } elseif ($case[3] -in @('selected-text','selected-image')) {
    if ($frame.module -cne 'tools' -or $frame.args[0] -cne $plan.hosts.path -or $frame.args[1] -cne $case[3]) {
      throw 'Unexpected picker role or path'
    }
    if ($case[3] -eq 'selected-text') {
      if ($frame.args.Count -ne 3 -or $frame.args[2] -cne $plan.hosts.expected) { throw 'Unexpected import request' }
      $argJson='["C:\\FlyEnv-Native-PoC\\app\\待选.ini","selected-text","'+$plan.hosts.expected+'"]'
    } else {
      if ($frame.args.Count -ne 4 -or $frame.args[2] -cne $plan.hosts.data -or $frame.args[3] -cne $plan.hosts.expected) {
        throw 'Unexpected preview write request'
      }
      $argJson='["C:\\FlyEnv-Native-PoC\\app\\预览.png","selected-image","'+$plan.hosts.data+'","'+$plan.hosts.expected+'"]'
    }
  } elseif ($case[3] -eq 'tomcat') {
    if ($frame.module -cne 'tools' -or $frame.args[0] -cne $plan.hosts.path -or $frame.args[1] -cne 'tomcat-xml') {
      throw 'Unexpected Tomcat role or path'
    }
    $prefix='["C:\\FlyEnv-Native-PoC\\tomcat\\profiles\\tomcat10\\conf\\web.xml","tomcat-xml",'
    if ($frame.function -eq 'readFileByRoot') {
      if ($frame.args.Count -ne 3 -or $frame.args[2] -cne 'tomcat-v1') { throw 'Unexpected Tomcat snapshot request' }
      $argJson=$prefix+'"tomcat-v1"]'
    } else {
      if ($frame.args.Count -ne 4 -or $frame.args[2] -cne $plan.hosts.data -or $frame.args[3] -cne $witness) {
        throw 'Unexpected Tomcat write request'
      }
      $argJson=$prefix+'"'+$plan.hosts.data+'","'+$witness+'"]'
    }
  } elseif ($case[3] -eq 'php') {
    if ($frame.module -cne 'tools' -or $frame.args[0] -cne $plan.hosts.path -or $frame.args[1] -cne 'php-ini') {
      throw 'Unexpected PHP role or path'
    }
    $prefix='["C:\\FlyEnv-Native-PoC\\app\\php\\8.4\\php.ini","php-ini",'
    if ($frame.function -eq 'readFileByRoot') {
      if ($frame.args.Count -ne 4 -or $frame.args[3] -cne $plan.hosts.launcher -or $frame.args[2] -cne 'php-v1') { throw 'Unexpected PHP snapshot request' }
      $argJson=$prefix+'"php-v1","bin\\x64\\php-cgi.exe"]'
    } else {
      if ($frame.args.Count -ne 5 -or $frame.args[4] -cne $plan.hosts.launcher -or $frame.args[2] -cne $plan.hosts.data -or $frame.args[3] -cne $witness) {
        throw 'Unexpected PHP write request'
      }
      $argJson=$prefix+'"'+$plan.hosts.data+'","'+$witness+'","bin\\x64\\php-cgi.exe"]'
    }
  } elseif ($frame.function -in @('readFileByRoot','writeFileByRoot')) {
    $path = [IO.Path]::Combine([Environment]::SystemDirectory,'drivers\etc\hosts')
    if ($frame.module -cne 'tools' -or $frame.args[0] -cne $path) { throw 'Uncontrolled Windows target' }
    $pathJson=ConvertTo-Json -InputObject $path -Compress
    if ($frame.function -eq 'readFileByRoot') {
      if ($frame.args.Count -ne 2 -or $frame.args[1] -cne 'hosts-v1') { throw 'Unexpected hosts snapshot request' }
      $argJson = '['+$pathJson+',"hosts-v1"]'
    } else {
      if ($frame.args.Count -ne 3 -or $frame.args[1] -cne $hostsSample -or $frame.args[2] -cne $witness) { throw 'Unexpected checked hosts write request' }
      $argJson = '['+$pathJson+',"127.0.0.1 example.test\r\n# \u003c\u0026\u003e 中文 工作区","'+$witness+'"]'
    }
  } else {
    if ($frame.module -cne 'helper' -or $frame.args.Count) { throw 'Unexpected probe arguments' }
    $argJson = '[]'
  }
  $canonical = @($frame.key,$frame.module,$frame.function,$argJson,$frame.ts,$frame.nonce,$frame.clientPid,$frame.clientExe) -join '|'
  $check = [Security.Cryptography.HMACSHA256]::new([byte[]]::new(32))
  try { $expected = [BitConverter]::ToString($check.ComputeHash([Text.Encoding]::UTF8.GetBytes($canonical))).Replace('-','').ToLowerInvariant() }
  finally { $check.Dispose() }
  if ($expected -cne $frame.sig) { throw "RPC canonicalization failed for $($frame.function)" }
}
Write-Output 'Private pipe round trips, dispatch identity, signatures and lost replies passed'

& {
  $sample=[IO.Path]::GetTempFileName()
  $config=[IO.Path]::GetTempFileName()
  try {
    $record=@{schemaVersion=1;helperProtocol=52;sid=$identity.sid;instanceId=$identity.instanceId
      pipeName=$identity.pipeName;helperSha256=(Get-FileHash $sample -Algorithm SHA256).Hash
      keyPath=$sample;allowedRootsPath=$sample;executable=$sample}
    $identity=$record.Clone()
    $identity.instanceConfigPath=$config
    $plan=$plan.Clone()
    $plan.task='$null = $true'
    [IO.File]::WriteAllText($config,($record | ConvertTo-Json))
    Assert-FlyEnvTask $false
    foreach ($key in @('schemaVersion','helperProtocol','sid','instanceId','pipeName','helperSha256')) {
      $saved=$record[$key]
      if ($saved -is [int]) { $record[$key]=[string]$saved } else { $record[$key]=@($saved) }
      [IO.File]::WriteAllText($config,($record | ConvertTo-Json))
      try { Assert-FlyEnvTask $false; throw "Accepted invalid $key" }
      catch { if ($_.Exception.Message -notlike 'helper_task_invalid:*') { throw } }
      $record[$key]=$saved
    }
  } finally { [IO.File]::Delete($sample); [IO.File]::Delete($config) }
}
Write-Output 'Strict instance schema and protocol passed'
function Assert-FlyEnvTask { }
function Invoke-FlyEnvRpc($method) {
  if ($method -eq 'version') { return $versionFixture }
  return $healthFixture
}
$versionFixture = 52
$healthFixture = @{pid=42;version=52;sid=$identity.sid;instanceId=$identity.instanceId}
Assert-FlyEnvHealth
foreach ($pair in @(@('version',50),@('pid',0),@('pid','42'),@('sid','S-1-5-18'),@('instanceId','different'))) {
  $saved = $healthFixture[$pair[0]]
  $healthFixture[$pair[0]] = $pair[1]
  try { Assert-FlyEnvHealth; throw 'Unexpected healthy result' } catch { if ($_.Exception.Message -notlike 'helper_health_invalid:*') { throw } }
  $healthFixture[$pair[0]] = $saved
}
$versionFixture='52'
try { Assert-FlyEnvHealth; throw 'Invalid version accepted' } catch { if ($_.Exception.Message -notlike 'helper_version_mismatch:*') { throw } }
Write-Output 'Health and instance checks passed'

# The real decision code executes against stand-ins for privileged effects.
# Business requests may recover an existing task but may not install.
& {
  function Assert-FlyEnvHealth { if ($failure) { throw $failure } }
  function Assert-FlyEnvTask($start) { if (!$start) { throw 'Unexpected task mode' }; $script:observed += 'recover' }
  function Wait-FlyEnvHealth($seconds) {
    $script:observed += "wait$seconds"
    if ($seconds -eq 10 -and !$recovered) { throw 'helper_start_timeout:Task offline' }
  }
  function Invoke-FlyEnvAction($action) {
    $script:observed += $action
    if ($installFailure) { throw $installFailure }
  }
  $savedOperation = $plan.operation
  foreach ($op in @('hostsHelper','recoverHelper','check','repair')) {
    $plan.operation = $op
    foreach ($failure in @('', 'helper_pipe_unreachable:offline','helper_version_mismatch:old','helper_signature_invalid:bad','helperUncertain:disconnected')) {
      foreach ($recovered in @($true,$false)) {
        $script:observed = @()
        $installFailure = ''
        $result = $null
        $problem = ''
        try { $result = Confirm-FlyEnvReady } catch { $problem = $_.Exception.Message }
        $recovery = $failure -like 'helper_pipe_unreachable:*' -and $op -ne 'check'
        $expected = if ($recovery) { 'recover wait10' } else { '' }
        if (!$failure -or ($recovery -and $recovered)) {
          if ($problem -or $result -ne $false) { throw 'Ready/recovered is not an installation' }
        } elseif ($op -eq 'repair') {
          $expected = ($expected + ' install wait30').Trim()
          if ($problem -or $result -ne $true) { throw 'Only confirmed repair installs' }
        } elseif ($op -eq 'check' -or $failure -like 'helperUncertain:*' -or
            ($op -eq 'recoverHelper' -and $failure -like 'helper_signature_invalid:*')) {
          if ($problem -ne $failure) { throw "Unexpected replacement of $failure" }
        } elseif ($problem -notlike 'helperUnavailable:*') { throw "Missing independent confirmation $problem" }
        if (($script:observed -join ' ') -ne $expected) { throw "Unexpected effects for $op $failure" }
      }
    }
  }
  $fixture = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString('N'))
  [void][IO.Directory]::CreateDirectory($fixture)
  try {
    $identity = @{instanceRoot=$fixture}
    [IO.File]::WriteAllText((Join-Path $fixture 'startup.log'), 'IGNORE' + ('a' * 3072) + 'END')
    $failure = 'helper_key_missing:missing'
    $plan.operation = 'repair'
    foreach ($installFailure in @('elevation_uac_cancelled:cancelled','helper_execution_failed:failed')) {
      try { Confirm-FlyEnvReady; throw 'Failure was lost' }
      catch {
        $reason = $_.Exception.Message
        if (!$reason.StartsWith($installFailure) -or $reason.Contains('IGNORE')) { throw }
        if ($installFailure -like '*cancelled*') {
          if ($reason -ne $installFailure) { throw }
        } elseif (!$reason.EndsWith('END') -or !$reason.Contains('Startup log')) { throw }
      }
    }
  } finally { [IO.Directory]::Delete($fixture,$true) }
  $plan.operation = $savedOperation
}
Write-Output '40 business, recovery, check and installation cases and bounded diagnostics passed'

. (Join-Path $PSScriptRoot 'verify-helper-install-errors.ps1')

# The pinned installer sets LASTEXITCODE and calls exit from its script block.
# The authenticated child must still emit exactly one terminal receipt. These
# fixtures use the current non-elevated interpreter and no system operation.
foreach ($code in @(0,1)) {
  $pipeName = 'FHT.'+[Guid]::NewGuid().ToString('N').Substring(0,16)
  $nonce = [Guid]::NewGuid().ToString()
  $server = [IO.Pipes.NamedPipeServerStream]::new($pipeName,[IO.Pipes.PipeDirection]::InOut,1,[IO.Pipes.PipeTransmissionMode]::Byte,[IO.Pipes.PipeOptions]::Asynchronous)
  $program = $plan.child.Replace('#PIPE#',$pipeName).Replace('#NONCE#',$nonce).Replace('#OPERATION#',('$global:LASTEXITCODE = '+$code+'; exit '+$code))
  # Unix .NET lacks the Windows constructor with PipeAccessRights. The
  # production ACLs and token checks still require a Windows integration run.
  if ([Environment]::OSVersion.Platform -ne [PlatformID]::Win32NT) {
    $program = $program.Replace('[IO.Pipes.PipeAccessRights]::ReadWrite','[IO.Pipes.PipeDirection]::InOut')
  }
  $childFile = [IO.Path]::Combine([IO.Path]::GetTempPath(),($nonce+'.ps1'))
  $process = $null
  try {
    [IO.File]::WriteAllText($childFile,$program,[Text.UTF8Encoding]::new($false))
    $waiting = $server.WaitForConnectionAsync()
    $info = [Diagnostics.ProcessStartInfo]::new()
    $info.FileName = [Diagnostics.Process]::GetCurrentProcess().MainModule.FileName
    $info.UseShellExecute = $false
    $info.Arguments = '-NoProfile -NonInteractive -File "' + $childFile + '"'
    $process=[Diagnostics.Process]::Start($info)
    if (!$waiting.Wait(15000)) { throw 'No child greeting' }
    if ([FlyEnvActionPipe]::ReadLine($server,256,10000) -cne $nonce) {throw 'Child nonce mismatch'}
    $writer = [IO.StreamWriter]::new($server,[Text.UTF8Encoding]::new($false),4096,$true)
    $writer.WriteLine('READY')
    $writer.Flush()
    $reply = [FlyEnvActionPipe]::ReadLine($server,131072,15000) | ConvertFrom-Json
    if ($reply.nonce -cne $nonce -or $reply.exitCode -ne $code) { throw 'Missing or incorrect installer receipt' }
    $writer.Dispose()
    if (!$process.WaitForExit(10000)) { throw 'Child did not exit' }
  } finally {
    $server.Dispose()
    if ($null -ne $process) {
      if (!$process.HasExited) { $process.Kill(); $process.WaitForExit() }
      $process.Dispose()
    }
    [IO.File]::Delete($childFile)
  }
}
Write-Output 'Installer exit 0 and 1 both returned authenticated terminal receipts'
