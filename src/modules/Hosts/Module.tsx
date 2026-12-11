import { Clipboard, signal } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { lazyModule } from "../../core/Module/LazyService"
import { confirm } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations, Site, SiteDraft, SiteList } from "./Wire"
import { Page, type Draft } from "./Page"
import { siteText } from "./lang"

const emptySite = (): SiteDraft =>
  ({ name: "", alias: "", root: "", httpPort: 80, httpsPort: 443, useSsl: false, cert: "", key: "", phpBin: null })

export function createHostsModule(loadPhp: () => Promise<Installation[]>, server: {
  running(engine: "apache" | "nginx" | "caddy" | "frankenphp"): boolean
  refresh(): void
}) {
  return lazyModule({
    typeFlag: "hosts", moduleType: "site", label: { en: "Site", zh: "站点" }, asideIndex: 0,
    icon: "host", isService: false, isTray: false, capabilities: [],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("hosts")
    const snapshot = signal<SiteList | undefined>(undefined)
    const draft = signal<(Draft & { revision: string }) | undefined>(undefined)
    const error = signal("")
    const dirty = signal(false)
    const busy = signal(false)
    const hostsDirty = signal(false)
    const hostsBusy = signal(false)
    const versions = signal<Installation[]>([])
    const versionError = signal("")
    let reading: Promise<boolean> | undefined
    const load = (): Promise<boolean> => {
      if (reading) return reading
      return reading = client.specific("sites", {})
        .then(data => {
          if (!current()) return false
          snapshot.set(data)
          error.set("")
          return true
        })
        .catch(cause => {
          if (current()) error.set(cause instanceof Error ? cause.message : String(cause))
          return false
        })
        .finally(() => { reading = undefined })
    }
    const lookup = async () => {
      try {
        const rows = await loadPhp()
        if (current()) {
          versions.set(rows)
          versionError.set("")
        }
      } catch (cause) {
        if (current()) versionError.set(String(cause))
      }
    }
    const edit = (row?: Site) => {
      const base = snapshot()
      if (!base || busy()) return
      const { id, ...site } = row ?? { id: undefined, ...emptySite() }
      error.set("")
      dirty.set(false)
      draft.set({ id, site, httpPort: String(site.httpPort), httpsPort: String(site.httpsPort),
        apachePort: site.apachePort ? String(site.apachePort) : "", apacheHttpsPort: site.apacheHttpsPort ? String(site.apacheHttpsPort) : "",
        caddyPort: site.caddyPort ? String(site.caddyPort) : "",
        frankenphpPort: (site.frankenphpPort ?? site.caddyPort) ? String(site.frankenphpPort ?? site.caddyPort) : "",
        frankenphpTouched: false,
        caddyHttpsPort: site.caddyHttpsPort ? String(site.caddyHttpsPort) : "",
        frankenphpHttpsPort: site.frankenphpHttpsPort ? String(site.frankenphpHttpsPort) : "",
        frankenphpHttpsTouched: false, revision: base.revision })
      void lookup()
    }
    const close = async () => {
      if (busy() || (dirty() && !await confirm(t("modified"), t("discard")))) return
      if (!current()) return
      dirty.set(false)
      draft.set(undefined)
      error.set("")
    }
    const workflow = async (write: () => Promise<SiteList>) => {
      if (!current() || busy() || reading) return false
      busy.set(true)
      error.set("")
      try {
        const result = await write()
        server.refresh()
        if (current()) snapshot.set(result)
        return current()
      } catch (cause) {
        if (current()) error.set(cause instanceof Error ? cause.message : String(cause))
        return false
      } finally {
        if (current()) busy.set(false)
      }
    }
    const save = async (site: SiteDraft) => {
      const editing = draft()
      if (!editing) return
      if (await workflow(() => client.specific("saveSite", { id: editing.id, revision: editing.revision, site }))) {
        dirty.set(false)
        draft.set(undefined)
      }
    }
    const remove = async (row: Site) => {
      const base = snapshot()
      if (!base || busy() || !await confirm(siteText("remove"), row.name)) return
      await workflow(() => client.specific("removeSite", { id: row.id, revision: base.revision }))
    }
    const copyCertificateAuthority = async () => {
      const authority = await client.specific("siteCertificateAuthority", {})
      if (!current()) return
      if (!authority) {
        fail(siteText("issueBeforeCopy"))
        return
      }
      const status = await Clipboard.writeText(authority.certificate)
      if (current()) notify(status === "failed" ? "clipboardError" : "copied", undefined, status === "failed")
    }
    const apply = () => { void workflow(() => client.specific("applySites", {})).catch(fail) }
    return {
      page: () => <Page snapshot={snapshot()} draft={draft()} busy={busy()} error={error()} nginxRunning={server.running("nginx")} apacheRunning={server.running("apache")} caddyRunning={server.running("caddy")} frankenphpRunning={server.running("frankenphp")}
        siteBindings={() => client.specific("siteBindings", {})}
        copyCertificateAuthority={() => void copyCertificateAuthority().catch(fail)}
        siteCertificateTrust={() => client.specific("siteCertificateTrust", {})}
        siteUrl={binding => client.specific("siteUrl", binding)}
        readHosts={() => client.specific("systemHostsPreview", {})}
        hostsWriter={{
          stateChanged: (changed, working) => { hostsDirty.set(changed); hostsBusy.set(working) },
          status: () => client.specific("systemHostsWriterStatus", {}),
          prepare: args => client.specific("prepareSystemHosts", args),
          commit: id => client.specific("commitSystemHosts", { id }),
          cancel: id => client.specific("cancelSystemHosts", { id }),
        }}
        versions={versions()} versionError={versionError()} lookup={lookup}
        edit={edit} close={close} save={save} remove={remove} apply={apply}
        change={patch => {
          if (!draft() || busy()) return
          draft.set({...draft()!, ...patch})
          dirty.set(true)
        }} refresh={() => void load()} />,
      initialize: load,
      dirty: () => dirty() || hostsDirty(),
      inUse: () => busy() || hostsBusy(),
    }
  })
}
