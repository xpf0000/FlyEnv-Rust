import type { SiteCertificateStatus } from "./Wire"

export interface CertificateActions {
  copy(target: "command" | "path"): Promise<void>
  reveal(): Promise<void>
  status(): Promise<SiteCertificateStatus>
}

// Copy only. The path comes from the registered public CA, never from an
// editor field. Quote it as one shell word even in a custom data directory.
export function macTrustCommand(certificate: string) {
  const quoted = "'" + certificate.replace(/'/g, "'\\''") + "'"
  return "/usr/bin/sudo /usr/bin/security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain " + quoted
}
