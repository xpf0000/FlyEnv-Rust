# Run the production .NET public-PEM checks in a private scratch directory.
# Only the fixed user-directory lookup and the store object are substituted.
param([string]$Source)
$ErrorActionPreference='Stop'
$base=[IO.Directory]::CreateTempSubdirectory('flyenv-site-cert-')
$rsa=[Security.Cryptography.RSA]::Create(2048)
try {
  $factory=[Security.Cryptography.X509Certificates.CertificateRequest]::new('CN=FlyEnv-Root-CA',$rsa,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
  $factory.CertificateExtensions.Add([Security.Cryptography.X509Certificates.X509BasicConstraintsExtension]::new($true,$true,0,$true))
  $factory.CertificateExtensions.Add([Security.Cryptography.X509Certificates.X509KeyUsageExtension]::new([Security.Cryptography.X509Certificates.X509KeyUsageFlags]::KeyCertSign,$true))
  $now=[DateTimeOffset]::Now
  $root=$factory.CreateSelfSigned($now.AddMinutes(-10),$now.AddDays(1))
  $body=$Source.Substring(0,$Source.IndexOf('$certificateItem = '))
  if (!$body.Contains('function Invoke-FlyEnvCertificate')) { throw 'Missing certificate implementation' }
  $desktop=@{local=$base.FullName}
  $body=$body.Replace('$path -notmatch ''^[a-z]:[\\/]'')','!$path)')
  . ([ScriptBlock]::Create($body))
  $fingerprint=Get-FlyEnvRootFingerprint $root.RawData
  $item=@{install=$false;fingerprint=$fingerprint}
  $store=[pscustomobject]@{Certificates=@([pscustomobject]@{Subject='CN=FlyEnv-Root-CA';RawData=[byte[]]@(1,2,3)});adds=0;closed=0;deny=$false;writable=$false}
  $store|Add-Member ScriptMethod Open {param($flags)
    if ($this.deny) { throw 'Query denied' }
    $this.writable=!!($flags -band [Security.Cryptography.X509Certificates.OpenFlags]::ReadWrite)
  }
  $store|Add-Member ScriptMethod Close {$this.closed++}
  $store|Add-Member ScriptMethod Add {param($cert)
    if (!$this.writable -or $cert.HasPrivateKey -or $cert.Subject -cne 'CN=FlyEnv-Root-CA') { throw 'Unexpected import' }
    $this.Certificates+=@([pscustomobject]@{Subject=$cert.Subject;RawData=$cert.RawData})
    $this.adds++
  }
  $byName=@{install=$false;fingerprint=$null}
  if (!(Invoke-FlyEnvCertificate $store $byName) -or $store.writable -or $store.adds) { throw 'Different DER under the fixed name must skip import' }
  $store.Certificates[0].Subject='cn=flyenv-root-ca'
  if (!(Invoke-FlyEnvCertificate $store $byName)) { throw 'Windows subject lookup should ignore case' }
  $store.Certificates[0].Subject='CN=FlyEnv-Root-CA, O=X'
  if (Invoke-FlyEnvCertificate $store $byName) { throw 'Matched a substring of another subject' }
  $store.Certificates[0].Subject='CN=FlyEnv-Root-CA'
  try { $null=Invoke-FlyEnvCertificate $store @{install=$true;fingerprint=$null}; throw 'Imported without a fingerprint' }
  catch { if ($_.Exception.Message -notmatch 'Invalid site certificate request') { throw } }
  if ((Invoke-FlyEnvCertificate $store $item) -ne $false -or $store.writable -or $store.adds) { throw 'Name-only trust or unexpected import' }
  $store.deny=$true
  try { $null=Invoke-FlyEnvCertificate $store $item; throw 'Denied query interpreted as missing' }
  catch { if ($_.Exception.Message -notmatch 'Query denied') { throw } }
  $store.deny=$false
  $item.install=$true
  $directory=[IO.Path]::Combine($base.FullName,'FlyEnv-Native-PoC','hosts','certificates','authority')
  $null=[IO.Directory]::CreateDirectory($directory)
  $file=Join-Path $directory 'FlyEnv-Root-CA.crt'
  $pem=$root.ExportCertificatePem()
  foreach ($bad in @(($pem+$pem), 'malformed')) {
    [IO.File]::WriteAllText($file,$bad)
    try { $null=Invoke-FlyEnvCertificate $store $item; throw 'Imported invalid PEM' }
    catch { if ($_.Exception.Message -notmatch 'Expected one public certificate') { throw } }
  }
  [IO.File]::WriteAllText($file,$pem)
  $item.fingerprint='1'*64
  try { $null=Invoke-FlyEnvCertificate $store $item; throw 'Imported a replaced root' }
  catch { if ($_.Exception.Message -notmatch 'registered certificate changed') { throw } }
  if ($store.adds) { throw 'Certificate added before validation' }
  $item.fingerprint=$fingerprint
  if (!(Invoke-FlyEnvCertificate $store $item)) { throw 'No add receipt' }
  [IO.File]::Delete($file)
  if (!(Invoke-FlyEnvCertificate $store $item)) { throw 'Existing certificate re-opened' }
  $item.install=$false
  if (!(Invoke-FlyEnvCertificate $store $item) -or $store.writable -or $store.adds -ne 1) { throw 'Import or readback count' }
  Write-Output 'Fixed-name lookup, verified DER query, error, exact public root, changed/malformed PEM rejection, add-once and readback passed on a memory store'
} finally {
  if ($root) { $root.Dispose() }
  $rsa.Dispose()
  $base.Delete($true)
}
