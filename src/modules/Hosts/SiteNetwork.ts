import { signal } from "nsh"
import { confirm } from "../../components/UI"
import { t } from "../../lang"
import { siteText as text } from "./lang"
import type { SiteDnsRequest, SiteDnsStatus } from "./Wire"

function networkMessage(message: string) {
  return message.replace(/FlyEnv hosts block was edited independently|FlyEnv hosts receipt changed; review the system hosts file|unrecognized FlyEnv hosts block; review the system hosts file/g, text("reviewHosts"))
}

export interface NetworkTransport {
  // Only macOS has the explicit resolver enrollment step. Other desktops
  // authorize the hosts operation itself and never install from this switch.
  hostsOnly?: boolean
  read(): Promise<SiteDnsStatus>
  enroll(revision: string): Promise<SiteDnsStatus>
  apply(request: SiteDnsRequest): Promise<SiteDnsStatus>
}

// Only confirmed installations reach this callback. Their completion is
// independent of the following write, which can fail or take a long time.
export function createHelperSync(publish: () => Promise<boolean>) {
  const helperRevision = signal(0)
  const syncAfterHelper = async () => {
    helperRevision.update(value => value + 1)
    return publish()
  }
  return { helperRevision, syncAfterHelper }
}

// One owner for both project tabs, the manual hosts editor and the DNS panel.
// Opening either panel is read-only. Only an explicit action can prompt macOS.
export function createSiteNetwork(transport: NetworkTransport, current: () => boolean) {
  const state = signal<SiteDnsStatus | undefined>(undefined)
  const changing = signal(false)
  const importing = signal(false)
  const busy = () => changing() || importing()
  let generation = 0
  const track = async (operation: Promise<SiteDnsStatus>) => {
    const id = ++generation
    const raw = await operation
    const reply = raw.error ? {...raw, error:networkMessage(raw.error)} : raw
    if (id === generation && current()) state.set(reply)
    return reply
  }
  const status = () => track(transport.read())
  const change = async (request?: SiteDnsRequest, confirmed = false) => {
    if (busy() || !current()) throw new Error(t("busy"))
    changing.set(true)
    try {
      // A v50 installation or a helper enrolled to another data root must
      // never be replaced by a background refresh.
      let base = await status()
      if (!current()) return base
      if (request && base.revision !== request.revision) throw new Error(text("networkChanged"))
      if (!base.available && !transport.hostsOnly) {
        if (!confirmed && !await confirm(text("helperInstall"), text("helperConfirm"))) return base
        if (!current()) return base
        base = await track(transport.enroll(base.revision))
        if (!base.available) throw new Error(text("helperUnavailable"))
        // A standalone repair restores already enabled switches. A manual
        // editor must still commit the exact snapshot the user reviewed.
        if (confirmed && !request && (base.enabled || base.writeHosts)) {
          const { enabled, writeHosts, ipv6, revision } = base
          request = { enabled, writeHosts, ipv6, revision }
        }
      }
      if (!request || !current()) return base
      // The server validates the original settings and site set across
      // enrollment. Only the new authorized revision may commit the request.
      return await track(transport.apply({...request, revision: base.revision}))
    } catch (cause) {
      // A service can be installed even when the requested mapping fails.
      if (current()) await status().catch(() => undefined)
      const message = cause instanceof Error ? cause.message : String(cause)
      const detail = networkMessage(message)
      if (message !== detail) throw new Error(detail)
      throw cause
    } finally {
      changing.set(false)
    }
  }
  return {
    state, busy, changing, status,
    // HostsSettingsController.sync() shares the settings lock. Registration
    // already succeeded, so this write can finish after the page is gone.
    async syncAfterImport(write: () => Promise<boolean>) {
      if (busy()) return false
      importing.set(true)
      try { return await write() }
      finally { importing.set(false) }
    },
    configure: (request: SiteDnsRequest) => change(request),
    install: () => change(undefined, true),
    enableWriter: async () => (await change()).available,
  }
}
