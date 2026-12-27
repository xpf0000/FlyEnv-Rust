import { cleanup, Clipboard, effect, platform, signal, type JSX } from "nsh"
import { TomcatPanel } from "flyenv-native"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { lazyModule } from "../../core/Module/LazyService"
import { confirm } from "../../components/UI"
import { fail, messageError, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations, SaveSite, Site, SiteDraft, SiteList } from "./Wire"
import { Editor, Page, type Draft } from "./Page"
import { SiteToolbar, type ToolbarCommand } from "./Toolbar"
import type { SiteToolbarSlot } from "../../components/SiteTable"
import { LegacySiteImport, type LegacySiteActions } from "./LegacySiteImport"
import { SystemHosts } from "./SystemHosts"
import { SiteLogs, type SiteServer, type LogTarget } from "./SiteLogs"
import { SiteDns, dnsPending } from "./SiteDns"
import { SiteVhost, templateChoices, type VhostEditor } from "./SiteVhost"
import { macTrustCommand, type CertificateActions } from "./SiteCertificates"
import { siteEngines } from "./SiteEngines"
import { startFirstSite, type SiteOwner } from "./FirstSite"
import { createSiteNetwork } from "./SiteNetwork"
import type { RewriteSource } from "./SiteRewrite"
import { siteText } from "./lang"

const emptySite = (): SiteDraft =>
  ({ name: "flyenv-test-" + Math.random().toString(36).slice(2,10).padEnd(8,"0") + ".test", alias: "", root: "", httpPort: 80, httpsPort: 443, useSsl: false, cert: "", key: "", phpBin: null })

type Seed = { root: string; nginxRewrite: string }
type Projects = { fromSite(): void; sitePicker(): JSX.Element; siteBusy(): boolean }
export function createHostsModule(loadPhp: () => Promise<Installation[]>, server: {
  running(engine: SiteServer): boolean
  installed(engine: SiteServer): boolean | undefined
  runningPhp?(): string[]
  refresh(): void
  owner?: SiteOwner
  reloadTomcat?(revision: string): Promise<void>
  cron?(site: Site, items: Site[]): void
}, projects?: () => Projects, alternate?: () => {
  Page(p: { selector: SiteToolbarSlot; sync(): Promise<boolean> }): JSX.Element
  load(): Promise<boolean>
  dirty(): boolean
  busy(): boolean
}, openLicense?: () => void) {
  let start: ((seed: Seed) => Promise<boolean>) | undefined
  const seeded = signal(false)
  const error = signal("")
  const readError = signal("")
  let external: (() => JSX.Element) | undefined
  const owner = lazyModule({
    typeFlag: "hosts", moduleType: "site", label: { en: "Site", zh: "站点" }, asideIndex: 0,
    icon: "host", asideIcon: { size: 18, expandedEndPadding: 8 }, isService: false, isTray: false, capabilities: [],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("hosts")
    const snapshot = signal<SiteList | undefined>(undefined)
    const draft = signal<(Draft & { revision: string }) | undefined>(undefined)
    const dirty = signal(false)
    const busy = signal(false)
    const hostsDirty = signal(false)
    const hostsBusy = signal(false)
    const hostsOpen = signal(false)
    const vhost = signal<VhostEditor | undefined>(undefined)
    const configDirty = signal(false)
    const configBusy = signal(false)
    const logs = signal<LogTarget | undefined>(undefined)
    const dns = createSiteNetwork({
      read: () => client.specific("siteDnsStatus", {}),
      enroll: revision => client.specific("installSiteHelper", { install: true, revision }),
      apply: args => client.specific("configureSiteDns", args),
    }, current)
    const rewrites: RewriteSource = {
      watch: request => client.specific("siteRewriteFiles", request),
      read: path => client.specific("siteRewriteTemplate", {path}),
    }
    const dnsBusy = dns.busy
    const mapped = () => !!(dns.state()?.enabled || dns.state()?.writeHosts)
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
    const load = (toolbar = false): Promise<boolean> => {
      if (reading) return reading
      return reading = client.specific("sites", {})
        .then(data => {
          if (!current()) return false
          if (!toolbar && !dns.state() && !dnsBusy() && platform.os === "macos") void dns.status().catch(() => undefined)
          // Reading the registry cannot tell us whether a previous Web apply
          // succeeded. Keep its retry action until the same revision is applied
          // or the registration itself changes.
          const previous = snapshot()
          snapshot.set(previous?.applyError && data.revision === previous.revision && !data.applyError
            ? {...data, staged: previous.staged, applyError: previous.applyError}
            : data)
          if (data.items.some(item => item.phpBin && !versions().some(v => v.bin === item.phpBin))) void lookup()
          readError.set("")
          return true
        })
        .catch(cause => {
          if (current()) readError.set(cause instanceof Error ? cause.message : String(cause))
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
      const { id, isTop: _top, legacyReview: _legacyReview, ...site } = row ?? { id: undefined, isTop: undefined, legacyReview: undefined, ...emptySite(), ...seed }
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
    const services = (revision: string) => client.specific("siteServices", {revision})
    // Only an explicit Site UI save requests system trust. Older bridge
    // clients, including non-interactive site creators, remain private.
    const register = (args: SaveSite) => client.specific("saveSite",
      platform.os === "macos" && args.site.useSsl && args.site.autoSsl
        ? { ...args, trustCertificate: true } : args)
    const workflow = async (write: () => Promise<SiteList>, registration = true) => {
      if (!current() || busy() || reading) return false
      busy.set(true)
      error.set("")
      try {
        const result = await write()
        server.refresh()
        if (current()) {
          snapshot.set(result)
          readError.set("")
          if (registration && platform.os === "macos" && server.reloadTomcat) {
            try {
              const state = await services(result.revision)
              if (state.tomcatRunning && current()) await server.reloadTomcat(result.revision)
            } catch (cause) { if (current()) messageError(cause) }
          }
          await reportDns()
          if (current() && result.certificateError) {
            messageError(siteText("trustSaveFailed") + "\n" + result.certificateError)
          }
        }
        return current()
      } catch (cause) {
        if (current()) {
          const detail = cause instanceof Error ? cause.message : String(cause)
          const reason = detail === "Sites changed. Reload before saving." ? siteText("changed") :
            detail === "Select a built-in Nginx rewrite preset" ? siteText("rewriteUnsupported") : detail
          if (draft()) messageError(reason)
          else error.set(reason)
        }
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
        if (!await workflow(() => client.specific("applySites", {}), false)) {
          if (current()) fail(error() || t("busy"))
          return
        }
      }
    }
    const save = async (site: SiteDraft, park = false, rewriteStamp?: string) => {
      const editing = draft()
      if (!editing || busy()) return
      if (platform.os === "macos" && !editing.id && !site.phpBin) {
        if (!await confirm(siteText("warning"), siteText("noPhpWarning"))) return
        if (!current() || editing !== draft()) return
      }
      if (await workflow(() => register({ id: editing.id, revision: editing.revision, site, ...(park ? {park} : {}), ...(rewriteStamp ? {rewriteStamp} : {}) }))) {
        dirty.set(false)
        draft.set(undefined)
        const saved = snapshot()
        const fromProject = seeded()
        if (fromProject) {
          // A concurrent list reload can supersede first-site discovery. The
          // committed registration still belongs to both project tables.
          seeded.set(false)
          if (project() === "tomcat") await sites?.load()
          if (!current() || draft()) return
        }
        if (platform.os === "macos" && server.owner && !editing.id && saved?.total === 1 &&
            saved.items.length === 1 && !saved.applyError && !saved.items[0].legacyReview) {
          const matches = () => current() && saved === snapshot() && !busy()
          engines.observe(true)
          await engines.ready()
          if (!matches()) return
          await startFirstSite(saved.items[0], engines.installed, server.owner,
            async () => matches() && (await services(saved.revision)).firstSiteReady && matches(),
            messageError).catch(messageError)
          if (!current() || saved !== snapshot()) return
        }
        if (fromProject && !draft() && saved?.revision === snapshot()?.revision) await reportApplication()
      }
    }
    const remove = async (row: Site) => {
      const base = snapshot()
      if (!base || busy() || !await confirm(siteText("remove"), row.name)) return
      if (!current() || busy()) return
      deleting.set(row.id)
      try { await workflow(() => client.specific("removeSite", { id: row.id, revision: base.revision })) }
      finally { deleting.set("") }
    }
    const certificates: CertificateActions = {
      async copy(target) {
        const authority = await client.specific("siteCertificateAuthority", {})
        if (!current()) return
        if (!authority) throw new Error(siteText("issueBeforeCopy"))
        const value = target === "command" ? macTrustCommand(authority.certificate) : authority.certificate
        const status = await Clipboard.writeText(value)
        if (current()) notify(status === "failed" ? "clipboardError" : "copied", undefined, status === "failed")
      },
      async reveal() {
        const found = await client.specific("revealSiteAuthority", {})
        if (current() && !found) throw new Error(siteText("issueBeforeCopy"))
      },
      status: () => client.specific("siteCertificateStatus", {}),
    }
    const apply = () => { void workflow(() => client.specific("applySites", {}), false).catch(fail) }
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
    const legacyImport: LegacySiteActions | undefined = platform.os === "macos" ? {
          preview: path => client.specific("previewLegacySites", { path }),
          cancel: token => client.specific("cancelLegacySites", { token }),
          apply: async token => {
            const result = await client.specific("applyLegacySites", { token })
            if (!current()) return
            snapshot.set(result)
            if (project() === "tomcat") await sites?.load()
            await reportDns()
            if (reading) refreshSnapshot()
          },
    } : undefined
    const importOpen = signal(false)
    const project = signal("php")
    let restored = false
    let savingProject = Promise.resolve()
    const initialize = async () => {
      const reading = load()
      if (!restored && sites) {
        restored = true
        try {
          const selected = await client.specific("siteProject", {})
          if (current() && selected === "tomcat" && !draft() && !picked) {
            project.set(selected)
            await sites.load()
          }
        } catch (cause) { if (current()) fail(cause) }
      }
      return reading
    }
    let picked = false
    const selectProject = (value: string) => {
      if ((value !== "php" && value !== "tomcat") || project() === value) return
      picked = true
      project.set(value)
      savingProject = savingProject.then(async () => {
        await client.specific("siteProject", {project:value})
      }).catch(cause => {if (current()) fail(cause)})
      if (value === "php") refreshSnapshot()
      else void sites?.load()
    }
    const exportSites = async () => {
      if (platform.os === "macos") {
        const skipped = await TomcatPanel.exportWebSites()
        if (!current() || skipped == null) return
        if (skipped) notify(undefined, siteText("backupPartial").replace("{count}", String(skipped)), true)
        else notify("success")
        return
      }
      const text = await client.specific("exportSites", {})
      if (current() && await client.configTools.exportFile("hosts.json", text) && current()) notify("success")
    }
    const copyMappings = async () => {
      const lines = await client.specific("copySiteMappings", {})
      if (!current()) return
      const result = await Clipboard.writeText(lines)
      if (current()) notify(result === "failed" ? "clipboardError" : "copied", undefined, result === "failed")
    }
    const position = (revision: string, id: string, isTop: boolean, index: number) => {
      const source = snapshot()
      if (!source || busy() || !current() || reading) return
      busy.set(true)
      void client.specific("positionSite", {revision, id, isTop, index}).then(result => {
        // Sorting leaves the current runtime, activation failures and DNS untouched.
        if (current()) snapshot.set({...result, staged:source.staged, applyError:source.applyError})
      }).catch(fail).finally(() => {
        busy.set(false)
        if (invalidated) refreshSnapshot()
      })
    }
    const commands = (): ToolbarCommand[] => [
      {id:"site-export", label:siteText("hostExport"), disabled:!snapshot()?.total, run:() => void exportSites().catch(fail)},
      ...(legacyImport ? [{id:"site-import-backup", label:siteText("hostImport"), run:() => importOpen.set(true)}] : []),
      {id:"site-copy-mappings", label:siteText("hostCopy"), divided:true, run:() => void copyMappings().catch(fail)},
      ...(platform.os === "macos" ? [{id:"site-show-mappings", label:siteText("hostOpen"),
        run:() => void client.specific("revealSiteMappings", {}).catch(fail)}] : []),
      {id:"site-vhost-templates", label:siteText("vhostTemplate"), divided:true, children:templateChoices(vhost.set)},
      ...(picker ? [{id:"site-create-project", label:siteText("newProject"), hint:siteText("projectTip"), divided:true, run:picker.fromSite}] : []),
    ]
    const selector: SiteToolbarSlot = controls =>
      <SiteToolbar controls={controls} network={dns} tomcat={project() === "tomcat"} hasTomcat={!!sites}
        select={selectProject} openLicense={openLicense} commands={commands()}
        disabled={!!draft() || busy() || hostsBusy() || hostsDirty() || !!sites?.dirty() || !!sites?.busy()}
        openHosts={() => hostsOpen.set(true)} openDns={() => dnsOpen.set(true)} />
    const deleting = signal("")
    const park = async (row: Site) => {
      const base = snapshot()
      if (!base || busy() || !await confirm(siteText("warning"), siteText("formParkConfirm"))) return
      if (!current() || busy() || base.revision !== snapshot()?.revision) return
      const {id, isTop: _top, legacyReview: _legacy, ...site} = row
      await workflow(() => register({ id, site, revision: base.revision, park:true }))
    }
    start = async seed => {
      if (!current() || busy() || !snapshot() || draft()) return false
      // The Tomcat table edits the same registration without mounting WebSites.
      // Take the current revision before creating this new Web draft.
      if (project() === "tomcat" && !await load()) return false
      if (!current() || busy() || draft()) return false
      edit(undefined, seed)
      return true
    }
    external = () => <If when={!!draft()}>
      <Editor state={draft()!} busy={busy()} error={error()} versions={versions()} versionError={versionError()}
        lookup={lookup} close={close} save={save} change={change}
        certificates={certificates}
        rewrites={rewrites} openTemplates={target => void client.specific("openSiteTemplates", target ?? {}).catch(fail)} />
    </If>
    const engines = siteEngines(engine => server.installed(engine) ?? (platform.os === "macos" ? undefined : false))
    const hasWebSites = () => !!snapshot()?.items.some(item => !item.legacyReview)
    const refreshList = () => {
      engines.observe(hasWebSites(), true)
      return load(true)
    }
    function WebSites() {
      effect(() => engines.observe(hasWebSites()))
      cleanup(() => engines.observe(false))
      return <Page selector={selector} mapped={mapped()} park={park} position={position} deleting={deleting()} readError={readError()} snapshot={snapshot()} draft={draft()} busy={busy()} error={error()} nginxRunning={server.running("nginx")} apacheRunning={server.running("apache")} caddyRunning={server.running("caddy")} frankenphpRunning={server.running("frankenphp")}
        runningPhp={server.runningPhp?.()}
        config={{installed:engines.installed, show:vhost.set}}
        log={row => logs.set({id:row.id,name:row.name,revision:snapshot()!.revision})}
        cron={server.cron ? row => server.cron!(row, snapshot()?.items.filter(item => !item.legacyReview) ?? []) : undefined}
        actions={platform.os === "macos" ? {
          load: (id, revision, href) => client.specific("siteQr", { id, revision, href, export: false }),
          save: (id, revision, href) => TomcatPanel.saveWebSiteQr(id, revision, href),
          reveal: (id, revision) => client.specific("revealSite", { id, revision }),
        } : undefined}
        siteBindings={() => client.specific("siteBindings", {})}
        certificates={certificates}
        rewrites={rewrites} openTemplates={target => void client.specific("openSiteTemplates", target ?? {}).catch(fail)}
        siteUrl={binding => client.specific("siteUrl", binding)}
        versions={versions()} versionError={versionError()} lookup={lookup}
        quick={(revision, id, site) => workflow(() => register({revision, id, site}))}
        edit={edit} close={close} save={save} remove={remove} apply={apply}
        change={change} refresh={refreshList} />
    }
    return {
      page: () => <>
        <If when={project() === "tomcat"}>{Alternate ? <Alternate selector={selector} sync={reportDns} /> : null}</If>
        <If when={project() === "tomcat" && seeded()}><SeedEditor /></If>
        <If when={project() === "php"}><WebSites /></If>
        <If when={importOpen() && !!legacyImport}>
          <LegacySiteImport actions={legacyImport!} close={() => importOpen.set(false)} />
        </If>
        <If when={!!vhost()}>
          <SiteVhost client={client} editor={vhost()!} close={() => vhost.set(undefined)}
            stateChanged={(changed,working) => { configDirty.set(changed); configBusy.set(working) }}
            refresh={server.refresh} />
        </If>
        <If when={!!logs()}>
          <SiteLogs target={logs()!} installed={engines.installed} kind={async () => {
            const [kind] = await Promise.all([client.specific("siteLogKind", {}), engines.ready()])
            return kind
          }}
            request={args => client.specific("siteLog",args)} close={() => logs.set(undefined)} />
        </If>
        <If when={hostsOpen()}>
          <SystemHosts reveal={platform.os === "macos" ? () => client.specific("revealSystemHosts", {}) : undefined}
            read={() => client.specific("systemHostsPreview", {})}
            close={() => hostsOpen.set(false)} writer={{
              stateChanged: (changed, working) => { hostsDirty.set(changed); hostsBusy.set(working) },
              enable: platform.os === "macos" ? dns.enableWriter : undefined,
              status: () => client.specific("systemHostsWriterStatus", {}),
              prepare: args => client.specific("prepareSystemHosts", args),
              commit: id => client.specific("commitSystemHosts", { id }),
              cancel: id => client.specific("cancelSystemHosts", { id }),
            }} />
        </If>
        <If when={dnsOpen()}><SiteDns actions={dns} close={() => dnsOpen.set(false)} /></If>
        {Picker ? <Picker /> : null}</>,
      initialize, tick: refreshSnapshot,
      dirty: () => dirty() || configDirty() || hostsDirty() || !!sites?.dirty(),
      inUse: () => busy() || configBusy() || hostsBusy() || dnsBusy() || !!sites?.busy() || !!picker?.siteBusy(),
      dispose: () => { seeded.set(false); start = undefined; external = undefined },
    }
  })
  const SeedEditor = () => external?.() ?? <></>
  return {
    ...owner,
    async fromProject(seed: Seed) {
      if (!await owner.initialize?.()) {
        fail(readError() || error() || t("operationFailed"))
        return false
      }
      if (!await start?.(seed)) {
        if (readError()) fail(readError())
        else notify("busy")
        return false
      }
      return true
    },
    projectEditor: () => <If when={seeded()}><SeedEditor /></If>,
  }
}
