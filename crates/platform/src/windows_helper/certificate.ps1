# The renderer never supplies a path, a store, a command, or certificate bytes.
# Read LocalMachine/ROOT even when the file is missing. Import only the pinned
# public DER checked by the native registered-site owner.
function Get-FlyEnvRootFingerprint([byte[]]$der) {
  $hash = [Security.Cryptography.SHA256]::Create()
  try { return [BitConverter]::ToString($hash.ComputeHash($der)).Replace('-','').ToLowerInvariant() }
  finally { $hash.Dispose() }
}
function Read-FlyEnvRoot([string]$expected) {
  $path = $desktop.local
  if ($path -notmatch '^[a-z]:[\\/]') { throw 'Missing Windows user data directory' }
  foreach ($part in @('FlyEnv-Native-PoC','hosts','certificates','authority','FlyEnv-Root-CA.crt')) {
    $path = [IO.Path]::Combine($path,$part)
    if (([IO.File]::GetAttributes($path) -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw 'Redirected certificate path' }
  }
  $file = [IO.File]::Open($path,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
  try {
    if ($file.Length -le 0 -or $file.Length -gt 262144) { throw 'Invalid certificate size' }
    $reader = [IO.BinaryReader]::new($file)
    try { $text = [Text.Encoding]::ASCII.GetString($reader.ReadBytes([int]$file.Length)) }
    finally { $reader.Dispose() }
  } finally { $file.Dispose() }
  if ($text -cnotmatch '\A\s*-----BEGIN CERTIFICATE-----\s+([a-zA-Z0-9+/=\s]+?)\s+-----END CERTIFICATE-----\s*\z') { throw 'Expected one public certificate' }
  $der = [Convert]::FromBase64String($Matches[1])
  if ((Get-FlyEnvRootFingerprint $der) -cne $expected -or
      [Security.Cryptography.X509Certificates.X509Certificate2]::GetCertContentType($der) -ne [Security.Cryptography.X509Certificates.X509ContentType]::Cert) {
    throw 'The registered certificate changed'
  }
  $cert = [Security.Cryptography.X509Certificates.X509Certificate2]::new($der)
  $now = [DateTime]::Now
  if ($cert.HasPrivateKey -or $cert.Subject -cne 'CN=FlyEnv-Root-CA' -or $cert.Issuer -cne $cert.Subject -or
      $now -lt $cert.NotBefore -or $now -ge $cert.NotAfter -or !$cert.Extensions['2.5.29.19'].CertificateAuthority -or
      !$cert.Extensions['2.5.29.19'].HasPathLengthConstraint -or $cert.Extensions['2.5.29.19'].PathLengthConstraint -ne 0 -or
      !($cert.Extensions['2.5.29.15'].KeyUsages -band [Security.Cryptography.X509Certificates.X509KeyUsageFlags]::KeyCertSign)) {
    $cert.Dispose()
    throw 'Expected the private FlyEnv site authority public certificate'
  }
  return $cert
}
function Invoke-FlyEnvCertificate($store,$item) {
  $nameOnly = !$item.install -and $null -eq $item.fingerprint
  if ($item.install -isnot [bool] -or (!$nameOnly -and ($item.fingerprint -isnot [string] -or $item.fingerprint -cnotmatch '\A[a-f0-9]{64}\z'))) {
    throw 'Invalid site certificate request'
  }
  $flags = [Security.Cryptography.X509Certificates.OpenFlags]::OpenExistingOnly
  if ($item.install) { $flags = $flags -bor [Security.Cryptography.X509Certificates.OpenFlags]::ReadWrite }
  $store.Open($flags)
  try {
    foreach ($entry in $store.Certificates) {
      if ($entry.Subject -ne 'CN=FlyEnv-Root-CA') { continue }
      if ($nameOnly -or (Get-FlyEnvRootFingerprint $entry.RawData) -ceq $item.fingerprint) { return $true }
    }
    if (!$item.install) { return $false }
    $cert = Read-FlyEnvRoot $item.fingerprint
    try { $store.Add($cert) } finally { $cert.Dispose() }
    return $true
  } finally { $store.Close() }
}
$certificateItem = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('#CERTIFICATE#')) | ConvertFrom-Json
$rootStore = [Security.Cryptography.X509Certificates.X509Store]::new('Root',[Security.Cryptography.X509Certificates.StoreLocation]::LocalMachine)
$script:certificateResult = Invoke-FlyEnvCertificate $rootStore $certificateItem
$global:LASTEXITCODE = 0
