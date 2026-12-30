import type { SiteCertificateStatus, SiteList, SiteTrustRequest } from "./Wire"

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

export function siteTrustCommand(os: string, certificate: string) {
  if (os === "windows") {
    const path = certificate.replace(/^\\\\\?\\UNC\\/i,"\\\\").replace(/^\\\\\?\\/,"")
      .replace(/\\/g,"/").replace(/^[a-z]:/, drive => drive.toUpperCase())
    return 'certutil -addstore root "' + path + '"'
  }
  if (os !== "linux") return macTrustCommand(certificate)
  // Keep the path a single argument even for a profile containing spaces
  // or quote characters. The desktop only copies this fallback command.
  const path = "'" + certificate.replace(/'/g, "'\\''") + "'"
  return "sudo sh -c 'if [ -d /usr/local/share/ca-certificates ]; then " +
    'cp "$1" /usr/local/share/ca-certificates/FlyEnv-Root-CA.crt && update-ca-certificates; ' +
    'elif [ -d /etc/pki/ca-trust/source/anchors ]; then cp "$1" /etc/pki/ca-trust/source/anchors/FlyEnv-Root-CA.crt && update-ca-trust extract; ' +
    "else echo \"Unsupported Linux distribution\" && exit 1; fi' sh " + path
}

export type TrustResult = { certificateRequest?: string; certificateError?: string }
export type CompleteTrust = <T extends TrustResult>(saved: T) => Promise<Omit<T, "certificateRequest">>

export async function completeSiteTrust<T extends TrustResult>(saved: T, current: () => boolean,
  authorize: ((operation: () => Promise<boolean>) => Promise<boolean>) | undefined,
  commit: (value: SiteTrustRequest) => Promise<boolean>): Promise<Omit<T, "certificateRequest">> {
  if (!saved.certificateRequest || !authorize) return saved
  const {certificateRequest:ticket,...registration}=saved
  try {
    if (!current()) {
      await commit({ticket,cancel:true})
      return registration
    }
    const trusted=await authorize(()=>commit({ticket,...(!current()?{cancel:true}:{})}))
    if (trusted!==true && current()) throw Error("Missing certificate trust receipt")
    return registration
  } catch (cause) {
    if ((cause as {code?:string})?.code==="windows_choice_cancelled") {
      await commit({ticket,cancel:true}).catch(()=>false)
    }
    // The registration succeeded, and the caller must keep its new revision.
    return {...registration,certificateError:cause instanceof Error ? cause.message : String(cause)}
  }
}

// A Tomcat deployment may have repaired a sibling leaf in the same
// registry. That changes the revision without applying any Web server.
// Keep the retry outcome only while the Web rows are still the saved rows.
export function afterTomcatRestart(saved: SiteList, latest: SiteList): SiteList {
  if (saved.revision === latest.revision) return saved
  if ((saved.applyError || saved.staged) && !latest.applyError &&
    JSON.stringify(saved.items) === JSON.stringify(latest.items)) {
    return { ...latest, applyError: saved.applyError, staged: saved.staged }
  }
  return latest
}
