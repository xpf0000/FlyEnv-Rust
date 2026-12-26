import { Clipboard, platform, signal, type JSX } from "nsh"
import { TomcatPanel } from "flyenv-native"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { lazyModule } from "../../core/Module/LazyService"
import { Action, ChoiceField, confirm } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations, Site, SiteDraft, SiteList, SiteDnsStatus } from "./Wire"
import { AddSite, Editor, Page, type Draft } from "./Page"
import { SystemHosts } from "./SystemHosts"
import { SiteDns, dnsPending, type SiteDnsActions } from "./SiteDns"
import { siteText } from "./lang"

const emptySite = (): SiteDraft =>
  ({ name: "flyenv-test-" + Math.random().toString(36).slice(2,10).padEnd(8,"0") + ".test", alias: "", root: "", httpPort: 80, httpsPort: 443, useSsl: false, cert: "", key: "", phpBin: null })

type Seed = { root: string; nginxRewrite: string }
type Projects = { fromSite(): void; sitePicker(): JSX.Element; siteBusy(): boolean }
export function createHostsModule(loadPhp: () => Promise<Installation[]>, server: {
  running(engine: "apache" | "nginx" | "caddy" | "frankenphp"): boolean
  refresh(): void
  firstCaddySite?(revision: string): Promise<void>
}, projects?: () => Projects, alternate?: () => {
  Page(p: { selector: () => JSX.Element; add(count: () => number, disabled: () => boolean, open: () => void): JSX.Element; sync(): Promise<boolean> }): JSX.Element
  load(): Promise<void>
  dirty(): boolean
  busy(): boolean
}, openLicense?: () => void) {
  let start: ((seed: Seed) => boolean) | undefined
  const seeded = signal(false)
  const error = signal("")
  let external: (() => JSX.Element) | undefined
  const owner = lazyModule({
    typeFlag: "hosts", moduleType: "site", label: { en: "Site", zh: "站点" }, asideIndex: 0,
    icon: "host", isService: false, isTray: false, capabilities: [],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("hosts")
    const snapshot = signal<SiteList | undefined>(undefined)
    const draft = signal<(Draft & { revision: string }) | undefined>(undefined)
    const dirty = signal(false)
    const busy = signal(false)
    const hostsDirty = signal(false)
    const hostsBusy = signal(false)
    const hostsOpen = signal(false)
    const dnsBusy = signal(false)
    const mapped = signal(false)
    let networkRequest = 0
    const trackNetwork = async (reply: Promise<SiteDnsStatus>) => {
      const request = ++networkRequest
      const state = await reply
      if (current() && request === networkRequest) mapped.set(state.enabled || state.writeHosts)
      return state
    }
    const dns: SiteDnsActions = {
      status: () => trackNetwork(client.specific("siteDnsStatus", {})),
      configure: args => trackNetwork(client.specific("configureSiteDns", args)),
      install: () => trackNetwork(client.specific("installSiteHelper", { install: true })),
      working: dnsBusy.set,
    }
    const reportDns = async () => {
      if (platform.os !== "macos") return true
      try {
        const state = await dns.status()
        if (!current()) return false
        if (!dnsPending(state)) return true
        notify("sites.dnsPending", state.error ?? undefined, true)
        return !state.error
      } catch (cause) {
        if (current()) fail(cause, "sites.dnsPending")
      }
      return false
    }
    const versions = signal<Installation[]>([])
    const versionError = signal("")
    let reading: Promise<boolean> | undefined
    let invalidated = false
    function refreshSnapshot() {
      invalidated = true
      if (current() && !reading && !busy()) {
        invalidated = false
        void load()
      }
    }
    const load = (): Promise<boolean> => {
      if (reading) return reading
      return reading = client.specific("sites", {})
        .then(data => {
          if (!current()) return false
          if (!networkRequest && platform.os === "macos") void dns.status().catch(() => undefined)
          snapshot.set(data)
          error.set("")
          return true
        })
        .catch(cause => {
          if (current()) error.set(cause instanceof Error ? cause.message : String(cause))
          return false
        })
        .finally(() => { reading = undefined; if (invalidated) refreshSnapshot() })
    }
    let scan = 0
    const lookup = async () => {
      const attempt = ++scan
      try {
        const rows = await loadPhp()
        if (!current() || attempt !== scan) return
        versions.set(rows)
        versionError.set("")
        // Host/Edit.vue watches the installed list independently of the PHP
        // used by Composer. Retain an explicit choice made during discovery.
        const editing = draft()
        if (platform.os !== "macos" || !editing || editing.id || editing.runtimeTouched || editing.site.phpBin) return
        const first = rows.find(row => row.bin && /^\d+\.\d+/.test(row.version))
        if (first) draft.set({ ...editing, site: { ...editing.site, phpBin: first.bin } })
      } catch (cause) {
        if (current() && attempt === scan) versionError.set(String(cause))
      }
    }
    const edit = (row?: Site, seed?: Seed) => {
      const base = snapshot()
      if (!base || busy()) return
      const { id, legacyReview: _legacyReview, ...site } = row ?? { id: undefined, legacyReview: undefined, ...emptySite(), ...seed }
      error.set("")
      dirty.set(false)
      seeded.set(!!seed)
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
      seeded.set(false)
      error.set("")
    }
    const workflow = async (write: () => Promise<SiteList>) => {
      if (!current() || busy() || reading) return false
      busy.set(true)
      error.set("")
      try {
        const result = await write()
        server.refresh()
        if (current()) {
          snapshot.set(result)
          await reportDns()
        }
        return current()
      } catch (cause) {
        if (current()) error.set(cause instanceof Error ? cause.message : String(cause))
        return false
      } finally {
        if (current()) busy.set(false)
        if (invalidated) refreshSnapshot()
      }
    }
    const reportApplication = async () => {
      while (current() && snapshot()?.applyError) {
        const saved = snapshot()
        if (!await confirm(siteText("applyServers"), saved!.applyError!)) return
        if (!current() || saved !== snapshot()) return
        if (!await workflow(() => client.specific("applySites", {}))) {
          if (current()) fail(error() || t("busy"))
          return
        }
      }
      if (current() && snapshot()?.staged) notify("sites.stagedServers")
    }
    const save = async (site: SiteDraft, park = false) => {
      const editing = draft()
      if (!editing || busy()) return
      if (platform.os === "macos" && !editing.id && !site.phpBin) {
        if (!await confirm(siteText("warning"), siteText("noPhpWarning"))) return
        if (!current() || editing !== draft()) return
      }
      if (await workflow(() => client.specific("saveSite", { id: editing.id, revision: editing.revision, site, ...(park ? {park} : {}) }))) {
        dirty.set(false)
        draft.set(undefined)
        const saved = snapshot()
        if (!editing.id && saved?.items.length === 1 && !saved.applyError &&
            ((site.caddyPort ?? 0) >= 1024 || (site.useSsl && (site.caddyHttpsPort ?? 0) >= 1024))) {
          await server.firstCaddySite?.(saved.revision)
          if (!current() || saved !== snapshot()) return
        }
        if (seeded()) {
          seeded.set(false)
          await reportApplication()
        }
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
    const change = (patch: Partial<Draft>) => {
      if (!draft() || busy()) return
      draft.set({...draft()!, ...patch})
      dirty.set(true)
    }
    const picker = projects?.()
    const Picker = picker?.sitePicker
    const sites = alternate?.()
    const Alternate = sites?.Page
    const dnsOpen = signal(false)
    const add = (count: () => number, disabled: () => boolean, open: () => void) =>
      <AddSite id="tc-add" total={count()} disabled={disabled()} add={open} openLicense={openLicense} />
    const project = signal("php")
    const selector = () => <>
      <If when={!!sites}><ChoiceField id="site-project" label={siteText("title")} value={project()}
      items={[{ value: "php", title: siteText("phpProjects") }, { value: "tomcat", title: siteText("tomcatProjects") }]}
      disabled={!!draft() || busy() || hostsBusy() || hostsDirty() || dnsBusy() || !!sites?.dirty() || !!sites?.busy()}
      onChange={value => {
        if (project() === value) return
        project.set(value)
        if (value === "php") refreshSnapshot()
        else void sites?.load()
      }} /></If>
      <Action id="site-open-hosts" label={siteText("openHosts")} disabled={busy() || dnsBusy() || !!sites?.busy()}
        onPress={() => hostsOpen.set(true)} />
      <If when={platform.os === "macos"}>
        <Action id="site-dns" label={siteText("dns")} disabled={busy() || dnsBusy() || !!sites?.busy()}
          onPress={() => dnsOpen.set(true)} />
      </If>
    </>
    start = seed => {
      if (!current() || busy() || !snapshot() || draft()) return false
      edit(undefined, seed)
      return true
    }
    external = () => <If when={!!draft()}>
      <Editor state={draft()!} busy={busy()} error={error()} versions={versions()} versionError={versionError()}
        lookup={lookup} close={close} save={save} change={change}
        copyCertificateAuthority={() => void copyCertificateAuthority().catch(fail)}
        openTemplates={target => void client.specific("openSiteTemplates", target ?? {}).catch(fail)}
        siteCertificateTrust={() => client.specific("siteCertificateTrust", {})} />
    </If>
    return {
      page: () => <>
        <If when={project() === "tomcat"}>{Alternate ? <Alternate selector={selector} add={add} sync={reportDns} /> : null}</If>
        <If when={project() === "php"}><Page selector={selector} mapped={mapped()} openLicense={openLicense} createProject={picker?.fromSite} snapshot={snapshot()} draft={draft()} busy={busy()} error={error()} nginxRunning={server.running("nginx")} apacheRunning={server.running("apache")} caddyRunning={server.running("caddy")} frankenphpRunning={server.running("frankenphp")}
        legacyImport={platform.os === "macos" ? {
          preview: path => client.specific("previewLegacySites", { path }),
          cancel: token => client.specific("cancelLegacySites", { token }),
          apply: async token => {
            const result = await client.specific("applyLegacySites", { token })
            if (!current()) return
            snapshot.set(result)
            await reportDns()
            if (reading) refreshSnapshot()
          },
        } : undefined}
        actions={platform.os === "macos" ? {
          load: (id, revision, href) => client.specific("siteQr", { id, revision, href, export: false }),
          save: (id, revision, href) => TomcatPanel.saveWebSiteQr(id, revision, href),
          reveal: (id, revision) => client.specific("revealSite", { id, revision }),
        } : undefined}
        siteBindings={() => client.specific("siteBindings", {})}
        copyCertificateAuthority={() => void copyCertificateAuthority().catch(fail)}
        openTemplates={target => void client.specific("openSiteTemplates", target ?? {}).catch(fail)}
        siteCertificateTrust={() => client.specific("siteCertificateTrust", {})}
        siteUrl={binding => client.specific("siteUrl", binding)}
        versions={versions()} versionError={versionError()} lookup={lookup}
        quick={(revision, id, site) => workflow(() => client.specific("saveSite", {revision, id, site}))}
        edit={edit} close={close} save={save} remove={remove} apply={apply}
        change={change} refresh={() => void load()} /></If>
        <If when={hostsOpen()}>
          <SystemHosts read={() => client.specific("systemHostsPreview", {})}
            close={() => hostsOpen.set(false)} writer={{
              stateChanged: (changed, working) => { hostsDirty.set(changed); hostsBusy.set(working) },
              status: () => client.specific("systemHostsWriterStatus", {}),
              prepare: args => client.specific("prepareSystemHosts", args),
              commit: id => client.specific("commitSystemHosts", { id }),
              cancel: id => client.specific("cancelSystemHosts", { id }),
            }} />
        </If>
        <If when={dnsOpen()}><SiteDns actions={dns} close={() => dnsOpen.set(false)} /></If>
        {Picker ? <Picker /> : null}</>,
      initialize: load, tick: refreshSnapshot,
      dirty: () => dirty() || hostsDirty() || !!sites?.dirty(),
      inUse: () => busy() || hostsBusy() || dnsBusy() || !!sites?.busy() || !!picker?.siteBusy(),
      dispose: () => { seeded.set(false); start = undefined; external = undefined },
    }
  })
  const SeedEditor = () => external?.() ?? <></>
  return {
    ...owner,
    async fromProject(seed: Seed) {
      if (!await owner.initialize?.()) {
        fail(error() || t("operationFailed"))
        return false
      }
      if (!start?.(seed)) {
        notify("busy")
        return false
      }
      return true
    },
    projectEditor: () => <If when={seeded()}><SeedEditor /></If>,
  }
}
