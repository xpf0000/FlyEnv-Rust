import { Clipboard, platform, signal, type JSX } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { lazyModule } from "../../core/Module/LazyService"
import { ChoiceField, confirm } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations, Site, SiteDraft, SiteList } from "./Wire"
import { Editor, Page, type Draft } from "./Page"
import { SystemHosts } from "./SystemHosts"
import { siteText } from "./lang"

const emptySite = (): SiteDraft =>
  ({ name: "", alias: "", root: "", httpPort: 80, httpsPort: 443, useSsl: false, cert: "", key: "", phpBin: null })

type Seed = { root: string; nginxRewrite: string }
type Projects = { fromSite(): void; sitePicker(): JSX.Element; siteBusy(): boolean }
export function createHostsModule(loadPhp: () => Promise<Installation[]>, server: {
  running(engine: "apache" | "nginx" | "caddy" | "frankenphp"): boolean
  refresh(): void
  firstCaddySite?(revision: string): Promise<void>
}, projects?: () => Projects, alternate?: () => {
  Page(p: { selector: () => JSX.Element; preview(done: (synced: boolean) => void): JSX.Element }): JSX.Element
  load(): Promise<void>
  dirty(): boolean
  busy(): boolean
}) {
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
        if (current()) snapshot.set(result)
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
    const save = async (site: SiteDraft) => {
      const editing = draft()
      if (!editing || busy()) return
      if (platform.os === "macos" && !editing.id && !site.phpBin) {
        if (!await confirm(siteText("warning"), siteText("noPhpWarning"))) return
        if (!current() || editing !== draft()) return
      }
      if (await workflow(() => client.specific("saveSite", { id: editing.id, revision: editing.revision, site }))) {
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
    const preview = (done: (synced: boolean) => void) =>
      <SystemHosts read={() => client.specific("systemHostsPreview", {})}
        close={() => done(false)} onSynced={() => done(true)}
        writer={{
          stateChanged: (changed, working) => { hostsDirty.set(changed); hostsBusy.set(working) },
          status: () => client.specific("systemHostsWriterStatus", {}),
          prepare: args => client.specific("prepareSystemHosts", args),
          commit: id => client.specific("commitSystemHosts", { id }),
          cancel: id => client.specific("cancelSystemHosts", { id }),
        }} />
    const project = signal("php")
    const selector = () => <ChoiceField id="site-project" label={siteText("title")} value={project()}
      items={[{ value: "php", title: siteText("phpProjects") }, { value: "tomcat", title: siteText("tomcatProjects") }]}
      disabled={!!draft() || busy() || hostsBusy() || hostsDirty() || !!sites?.dirty() || !!sites?.busy()}
      onChange={value => {
        if (project() === value) return
        project.set(value)
        if (value === "php") refreshSnapshot()
        else void sites?.load()
      }} />
    start = seed => {
      if (!current() || busy() || !snapshot() || draft()) return false
      edit(undefined, seed)
      return true
    }
    external = () => <If when={!!draft()}>
      <Editor state={draft()!} busy={busy()} error={error()} versions={versions()} versionError={versionError()}
        lookup={lookup} close={close} save={save} change={change}
        copyCertificateAuthority={() => void copyCertificateAuthority().catch(fail)}
        siteCertificateTrust={() => client.specific("siteCertificateTrust", {})} />
    </If>
    return {
      page: () => <>
        <If when={project() === "tomcat"}>{Alternate ? <Alternate selector={selector} preview={preview} /> : null}</If>
        <If when={project() === "php"}><Page selector={sites ? selector : undefined} createProject={picker?.fromSite} snapshot={snapshot()} draft={draft()} busy={busy()} error={error()} nginxRunning={server.running("nginx")} apacheRunning={server.running("apache")} caddyRunning={server.running("caddy")} frankenphpRunning={server.running("frankenphp")}
        legacyImport={platform.os === "macos" ? {
          preview: path => client.specific("previewLegacySites", { path }),
          cancel: token => client.specific("cancelLegacySites", { token }),
          apply: async token => {
            const result = await client.specific("applyLegacySites", { token })
            if (!current()) return
            snapshot.set(result)
            if (reading) refreshSnapshot()
          },
        } : undefined}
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
        change={change} refresh={() => void load()} /></If>
        {Picker ? <Picker /> : null}</>,
      initialize: load, tick: refreshSnapshot,
      dirty: () => dirty() || hostsDirty() || !!sites?.dirty(),
      inUse: () => busy() || hostsBusy() || !!sites?.busy() || !!picker?.siteBusy(),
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
