import { cleanup, effect, openUrl, platform, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Popover, Sheet, Tooltip } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import { fail } from "../../core/Notification"
import { button, Glyph, Action, ChoiceField, Empty, Field, font, IconButton, panel, Toggle } from "../../components/UI"
import { t } from "../../lang"
import { siteText as text } from "./lang"
import { SystemHosts, type HostsWriter } from "./SystemHosts"
import { LegacySiteImport, type LegacySiteActions } from "./LegacySiteImport"
import type { Site, SiteDraft, SiteList, SiteProxy, SiteBinding, SiteCertificateTrust, SiteEngine, SiteProtocol, SystemHostsPreview } from "./Wire"

const supportsApache = platform.os !== "windows"
const supportsCaddy = ["macos", "linux"].includes(platform.os)
const frankenphpPort = (site: SiteDraft) => site.frankenphpPort ?? site.caddyPort ?? 0
const frankenphpHttpsPort = (site: SiteDraft) => site.frankenphpHttpsPort ?? site.caddyHttpsPort ?? 0
const webPort = (site: SiteDraft, engine: SiteEngine, protocol: SiteProtocol) => {
  if (protocol === "http") return engine === "caddy" ? site.caddyPort : frankenphpPort(site)
  return engine === "caddy" ? site.caddyHttpsPort : frankenphpHttpsPort(site)
}

export interface Draft {
  runtimeTouched?: boolean
  id?: string
  site: SiteDraft
  httpPort: string
  httpsPort: string
  apachePort: string
  apacheHttpsPort: string
  caddyPort: string
  frankenphpPort: string
  frankenphpTouched: boolean
  caddyHttpsPort: string
  frankenphpHttpsPort: string
  frankenphpHttpsTouched: boolean
}
interface PageProps {
  selector?: () => import("nsh").JSX.Element
  snapshot?: SiteList
  draft?: Draft
  busy: boolean
  nginxRunning: boolean
  apacheRunning: boolean
  caddyRunning: boolean
  frankenphpRunning: boolean
  error: string
  versions: Installation[]
  versionError: string
  lookup(): void
  createProject?: () => void
  legacyImport?: LegacySiteActions
  edit(site?: Site): void
  close(): void
  save(site: SiteDraft): void
  remove(site: Site): void
  apply(): void
  change(patch: Partial<Draft>): void
  hostsWriter?: HostsWriter
  siteBindings(): Promise<SiteBinding[]>
  siteUrl(binding: SiteBinding): Promise<string | null>
  copyCertificateAuthority(): void
  siteCertificateTrust(): Promise<SiteCertificateTrust>
  readHosts(): Promise<SystemHostsPreview>
  refresh(): void
}

function SiteMenu(p: { project?: () => void; importSites?: () => void; disabled: boolean }) {
  const menu = signal(false)
  return <Popover placement="bottom" align="end" offset={8} open={menu()} onOpenChange={e => menu.set(e.open)}
    popupClass="rounded bg-popover py-1 border border-border shadow-md"
    trigger={<Button testID="site-more" accessibilityLabel={text("more")} disabled={p.disabled}
      class={button + " size-8 border border-border"}><Glyph name="more1" size={18} /></Button>}>
    <If when={!!p.importSites}><Button testID="site-import-backup" accessibilityLabel={text("importBackup")}
      class="h-9 px-4 justify-center hover:bg-accent" onPress={() => { menu.set(false); p.importSites?.() }}>
      <Text class={font}>{text("importBackup")}</Text>
    </Button></If>
    <If when={!!p.project}><Button testID="site-create-project" accessibilityLabel={text("newProject")}
      tooltip={<Tooltip placement="bottom" delay={600} class="rounded bg-popover border border-border p-3">
        <Text class="max-w-[400px] text-sm text-popover-foreground">{text("projectTip")}</Text>
      </Tooltip>}
      class="h-9 px-4 justify-center hover:bg-accent" onPress={() => { menu.set(false); p.project?.() }}>
      <Text class={font}>{text("newProject")}</Text>
    </Button></If>
  </Popover>
}

export function Page(p: PageProps) {
  const search = signal("")
  const hostsOpen = signal(false)
  const importOpen = signal(false)
  const items = () => {
    const filter = search().trim().toLowerCase()
    return p.snapshot?.items.filter(site => [site.name, site.alias, site.root].some(value =>
      value.toLowerCase().includes(filter))) ?? []
  }
  const apache = () => supportsApache && (p.snapshot?.items.some(site => !site.legacyReview && (site.apachePort || (site.useSsl && site.apacheHttpsPort))) || !!p.snapshot?.applyError?.includes("Apache:"))
  const caddy = () => supportsCaddy && !!p.snapshot?.items.some(site => !site.legacyReview &&
    ((site.caddyPort ?? 0) >= 1024 || (site.useSsl && (site.caddyHttpsPort ?? 0) >= 1024)))
  const frankenphp = () => supportsCaddy && !!p.snapshot?.items.some(site => !site.legacyReview &&
    (frankenphpPort(site) >= 1024 || (site.useSsl && frankenphpHttpsPort(site) >= 1024)))
  const multiple = () => apache() || caddy() || frankenphp()
  const bindings = signal<SiteBinding[]>([])
  let request = 0
  let mounted = true
  cleanup(() => { mounted = false; request++ })
  const refreshBindings = async (snapshot: SiteList | undefined, running: boolean) => {
    const ticket = ++request
    bindings.set([])
    if (!snapshot || !running) return
    try {
      const result = await p.siteBindings()
      if (mounted && request === ticket) bindings.set(result)
    } catch (cause) {
      if (mounted && request === ticket) fail(cause)
    }
  }
  effect(() => {
    const caddy = p.caddyRunning
    const frankenphp = p.frankenphpRunning
    void refreshBindings(p.snapshot, caddy || frankenphp)
  })
  const binding = (site: Site, engine: SiteEngine, protocol: SiteProtocol) => bindings().find(active =>
    active.id === site.id && active.name === site.name && active.engine === engine &&
    active.protocol === protocol && active.port === webPort(site, engine, protocol))
  const visitBound = async (site: Site, engine: SiteEngine, protocol: SiteProtocol) => {
    const expected = binding(site, engine, protocol)
    if (!expected) return
    const ticket = request
    try {
      const url = await p.siteUrl(expected)
      if (!mounted || ticket !== request) return
      if (!url) {
        bindings.set(bindings().filter(active => active !== expected))
        fail(text("staleBinding"))
        return
      }
      await openUrl(url)
    } catch (cause) {
      if (mounted && ticket === request) fail(cause)
    }
  }
  const visit = (site: Site, tls = false, port?: number) => {
    const url = (tls ? "https://" : "http://") + site.name + ":" + (port ?? (tls ? site.httpsPort : site.httpPort))
    void openUrl(url).catch(fail)
  }
  return <View class={panel}>
    <View class="flex-row flex-wrap items-center gap-3 border-b border-border p-3">
      {p.selector ? p.selector() : <Text class="text-base font-semibold text-foreground">{text("title")}</Text>}
      <View class="min-w-[140px] flex-1">
        <Field id="site-search" value={search()} placeholder={text("search")} onChange={search.set} />
      </View>
      <Action id="site-open-hosts" label={text("openHosts")} onPress={() => hostsOpen.set(true)} />
      <IconButton id="site-refresh" name="icon_refresh" label={t("refresh")} disabled={p.busy} onPress={p.refresh} />
      <If when={!!p.snapshot?.items.some(site => !site.legacyReview) && !p.snapshot?.applyError}>
        <Action id="site-apply" label={text(multiple() ? "applyServers" : "apply")} disabled={p.busy} onPress={p.apply} />
      </If>
      <Action id="site-add" label={text("add")} disabled={p.busy || !p.snapshot} onPress={() => p.edit()} />
      <If when={!!p.createProject || !!p.legacyImport}>
        <SiteMenu project={p.createProject} importSites={p.legacyImport ? () => importOpen.set(true) : undefined}
          disabled={p.busy || !!p.draft || !p.snapshot} />
      </If>
    </View>
    <If when={!!p.snapshot?.applyError}>
      <View class="flex-row flex-wrap items-center gap-3 border-b border-border p-3">
        <Text class="select-text flex-1 text-sm text-destructive" accessibilityLiveRegion="polite">{p.snapshot?.applyError}</Text>
        <Action id="site-apply" label={text(multiple() ? "applyServers" : "apply")} onPress={p.apply} disabled={p.busy}/>
      </View>
    </If>
    <If when={!!p.snapshot?.staged && (!p.nginxRunning || (apache() && !p.apacheRunning) || (caddy() && !p.caddyRunning) || (frankenphp() && !p.frankenphpRunning)) && !p.snapshot?.applyError}>
      <Text class="px-3 py-2 text-sm text-muted-foreground">{text(multiple() ? "stagedServers" : "staged")}</Text>
    </If>
    <If when={!!p.error && !p.draft}>
      <Text class="select-text p-3 text-sm text-destructive" accessibilityLiveRegion="assertive">{p.error}</Text>
    </If>
    <Scroll class="min-h-0 flex-1">
      <If when={items().length > 0} else={
        <Empty label={!p.snapshot ? (p.error || t("loading")) : text(search() ? "noMatch" : "empty")} />
      }>
        <Each of={items()} key={site => site.id}>{site => <View testID={"site-row-" + site().id}
          class="min-h-[59px] flex-row flex-wrap items-center gap-3 border-b border-border px-3 py-2">
          <View class="min-w-[180px] flex-1 gap-1">
            <Text class={font + " font-semibold"}>{site().name}</Text>
            <Text class="select-text text-xs text-muted-foreground" style={{numberOfLines: 2}}>{site().root}</Text>
            <If when={!!site().legacyReview}>
              <Text testID={"site-review-" + site().id} class="text-xs text-muted-foreground">{text("reviewImportedSite")}</Text>
            </If>
          </View>
          <If when={!site().legacyReview}>
          <Action id={"site-http-" + site().id} label={"HTTP " + site().httpPort} onPress={() => visit(site())} />
          <If when={site().useSsl && site().httpsPort > 0}><Action id={"site-https-" + site().id}
            label={"HTTPS " + site().httpsPort} onPress={() => visit(site(), true)} /></If>
          <If when={supportsApache && !!site().apachePort}><Action id={"site-apache-http-" + site().id}
            label={"Apache HTTP " + site().apachePort} disabled={site().apachePort! < 1024} onPress={() => visit(site(), false, site().apachePort)} /></If>
          <If when={supportsApache && site().useSsl && !!site().apacheHttpsPort}><Action id={"site-apache-https-" + site().id}
            label={"Apache HTTPS " + site().apacheHttpsPort} disabled={site().apacheHttpsPort! < 1024} onPress={() => visit(site(), true, site().apacheHttpsPort)} /></If>
          <If when={supportsCaddy && (site().caddyPort ?? 0) >= 1024}>
            <Action id={"site-caddy-http-" + site().id} label={"Caddy HTTP " + site().caddyPort}
              disabled={!p.caddyRunning || !binding(site(), "caddy", "http")} onPress={() => void visitBound(site(), "caddy", "http")} />
          </If>
          <If when={supportsCaddy && frankenphpPort(site()) >= 1024}>
            <Action id={"site-frankenphp-http-" + site().id} label={"FrankenPHP HTTP " + frankenphpPort(site())}
              disabled={!p.frankenphpRunning || !binding(site(), "frankenphp", "http")} onPress={() => void visitBound(site(), "frankenphp", "http")} />
          </If>
          <If when={supportsCaddy && site().useSsl && (site().caddyHttpsPort ?? 0) >= 1024}>
            <Action id={"site-caddy-https-" + site().id} label={"Caddy HTTPS " + site().caddyHttpsPort}
              disabled={!p.caddyRunning || !binding(site(), "caddy", "https")} onPress={() => void visitBound(site(), "caddy", "https")} />
          </If>
          <If when={supportsCaddy && site().useSsl && frankenphpHttpsPort(site()) >= 1024}>
            <Action id={"site-frankenphp-https-" + site().id} label={"FrankenPHP HTTPS " + frankenphpHttpsPort(site())}
              disabled={!p.frankenphpRunning || !binding(site(), "frankenphp", "https")} onPress={() => void visitBound(site(), "frankenphp", "https")} />
          </If>
          </If>
          <Action id={"site-edit-" + site().id} label={text("editAction")} disabled={p.busy} onPress={() => p.edit(site())} />
          <Action id={"site-remove-" + site().id} label={t("remove")} disabled={p.busy} onPress={() => p.remove(site())} />
        </View>}</Each>
      </If>
    </Scroll>
    <If when={hostsOpen()}><SystemHosts read={p.readHosts} writer={p.hostsWriter} close={() => hostsOpen.set(false)} /></If>
    <If when={importOpen() && !!p.legacyImport}>
      <LegacySiteImport actions={p.legacyImport!} close={() => importOpen.set(false)} />
    </If>
    <If when={!!p.draft}>
      <Editor state={p.draft!} busy={p.busy} error={p.error} versions={p.versions} versionError={p.versionError}
        lookup={p.lookup} close={p.close} save={p.save} change={p.change}
        copyCertificateAuthority={p.copyCertificateAuthority} siteCertificateTrust={p.siteCertificateTrust} />
    </If>
  </View>
}

function SiteField(p: {id: string; title: string; value: string; disabled: boolean; change(value: string): void}) {
  return <View class="gap-1">
    <Text class={font}>{p.title}</Text>
    <Field id={p.id} value={p.value} placeholder={p.title} disabled={p.disabled} onChange={p.change} />
  </View>
}

export function Editor(p: Pick<PageProps, "busy" | "error" | "versions" | "versionError" | "lookup" | "close" | "save" | "change" | "copyCertificateAuthority" | "siteCertificateTrust"> & { state: Draft }) {
  const site = () => p.state.site
  const httpPort = () => p.state.httpPort
  const httpsPort = () => p.state.httpsPort
  const frankenphpHttpsInput = () => p.state.frankenphpHttpsTouched || site().frankenphpHttpsPort !== undefined
    ? p.state.frankenphpHttpsPort : p.state.caddyHttpsPort
  const choosing = signal(false)
  const checkingTrust = signal(false)
  const trust = signal<SiteCertificateTrust | undefined>(undefined)
  const message = signal("")
  const additional = signal(
    (p.state.site.caddyPort ?? 0) >= 1024 || frankenphpPort(p.state.site) >= 1024
    || !!p.state.site.reverseProxy?.length,
  )
  const inheritedFrankenPort = () => p.state.id && site().frankenphpPort == null && !p.state.frankenphpTouched
    ? p.state.caddyPort : p.state.frankenphpPort
  const proxies = () => site().reverseProxy ?? []
  const updateProxy = (index: number, patch: Partial<SiteProxy>) =>
    change({reverseProxy: proxies().map((proxy, i) => i === index ? {...proxy, ...patch} : proxy)})

  let mounted = true
  cleanup(() => { mounted = false })
  const checkTrust = async () => {
    if (checkingTrust() || p.busy) return
    checkingTrust.set(true)
    trust.set(undefined)
    try {
      const result = await p.siteCertificateTrust()
      if (mounted) trust.set(result)
    } catch (error) {
      if (mounted) fail(error)
    } finally {
      if (mounted) checkingTrust.set(false)
    }
  }
  const change = (patch: Partial<SiteDraft>) => p.change({site: {...site(), ...patch}})
  const choose = async () => {
    if (choosing() || p.busy) return
    choosing.set(true)
    try {
      const path = await FlyEnv.chooseProjectDirectory()
      if (mounted && path !== null) change({root: path})
    } catch (error) {
      if (mounted) fail(error)
    } finally {
      if (mounted) choosing.set(false)
    }
  }
  const save = () => {
    message.set("")
    const parse = (value: string) => /^\d+$/.test(value) && Number(value) >= 1 && Number(value) <= 65535
    const otherTls = (supportsApache && Number(p.state.apacheHttpsPort) > 0)
      || (supportsCaddy && (Number(p.state.caddyHttpsPort) > 0 || Number(frankenphpHttpsInput()) > 0))
    const emptyNginxTls = !httpsPort() || httpsPort() === "0"
    if (!parse(httpPort()) || (site().useSsl && !parse(httpsPort()) && !(emptyNginxTls && otherTls))) {
      message.set(text("ports"))
      return
    }
    for (const [value,old] of [[p.state.apachePort,site().apachePort],[p.state.apacheHttpsPort,site().apacheHttpsPort]] as const) {
      if (value && (!parse(value) || (Number(value) < 1024 && Number(value) !== old))) {
        message.set(text("apachePorts"))
        return
      }
    }
    for (const [value, stored] of [
      [p.state.caddyPort, site().caddyPort], [inheritedFrankenPort(), frankenphpPort(site())],
      [p.state.caddyHttpsPort, site().caddyHttpsPort], [frankenphpHttpsInput(), frankenphpHttpsPort(site())],
    ] as const) {
      if (value && (!parse(value) || (Number(value) < 1024 && Number(value) !== stored))) {
        message.set(text("servicePorts"))
        return
      }
    }
    const enginePorts = supportsCaddy ? {
      caddyPort: Number(p.state.caddyPort),
      caddyHttpsPort: Number(p.state.caddyHttpsPort),
      frankenphpHttpsPort: p.state.frankenphpHttpsTouched ? Number(frankenphpHttpsInput()) : site().frankenphpHttpsPort,
      frankenphpPort: p.state.frankenphpTouched || !p.state.id
        ? Number(p.state.frankenphpPort) : site().frankenphpPort,
    } : {}
    p.save({
      ...site(), ...enginePorts,
      ...(supportsApache ? {apachePort: Number(p.state.apachePort), apacheHttpsPort: Number(p.state.apacheHttpsPort)} : {}),
      httpPort: Number(httpPort()), httpsPort: parse(httpsPort()) ? Number(httpsPort()) : 0,
    })
  }
  const title = () => text(p.state.id ? "edit" : "add")
  const legacy = () => !site().phpBin && (site().phpVersion ?? 0) > 0 ? site().phpVersion : undefined
  const inheritedRuntime = () => "legacy:" + legacy()
  const legacyMatches = () => p.versions.filter(row =>
    Number(row.version.split(".").slice(0, 2).join("")) === legacy())
  const legacyLabel = () => {
    const matches = legacyMatches()
    if (matches.length === 1) return text("inheritedPhp") + " " + matches[0].version + " · " + matches[0].bin
    return text("inheritedPhp") + " " + legacy() + " · " + text(matches.length ? "ambiguousPhp" : "missingPhp")
  }
  const selectRuntime = (value: string) => {
    if (legacy() && value === inheritedRuntime()) return
    p.change({runtimeTouched: true, site: {...site(), phpBin: value === "static" ? null : value,
      phpVersion: (legacy() || site().phpVersion === 0) ? 0 : undefined}})
  }
  const choices = () => [
    ...(legacy() ? [{value: inheritedRuntime(), title: legacyLabel()}] : []),
    { value: "static", title: text("static") },
    ...p.versions.map(item => ({value: item.bin, title: item.version + " · " + item.bin})),
    ...(site().phpBin && !p.versions.some(item => item.bin === site().phpBin)
      ? [{value: site().phpBin!, title: site().phpBin!}] : []),
  ]
  return <Sheet open side="right" onOpenChange={event => { if (!event.open) p.close() }}
    accessibilityLabel={title()} backdropClass="bg-overlay" popupClass="bg-card"
    popupStyle={{ width: Math.min(500, windowSize().width - 20) }}>
    <View class="min-h-0 flex-1">
      <View class="flex-row items-center gap-3 border-b border-border p-3">
        <IconButton name="close" id="site-cancel" label={t("close")} disabled={p.busy} onPress={p.close} />
        <Text class="flex-1 text-base font-semibold text-foreground">{title()}</Text>
        <Action id="site-save" label={t("save")} disabled={p.busy} onPress={save} />
      </View>
      <Scroll class="min-h-0 flex-1">
        <View class="gap-3 p-4">
          <SiteField id="site-name" title={text("name")} value={site().name} disabled={p.busy} change={name => change({name})} />
          <SiteField id="site-alias" title={text("aliases")} value={site().alias} disabled={p.busy} change={alias => change({alias})} />
          <SiteField id="site-root" title={text("root")} value={site().root} disabled={p.busy} change={root => change({root})} />
          <Action id="site-choose-root" label={text("choose")} disabled={p.busy || choosing()} onPress={() => void choose()} />
          <SiteField id="site-http-port" title={text("httpPort")} value={httpPort()} disabled={p.busy} change={value => p.change({httpPort: value})} />
          <If when={supportsApache}><SiteField id="site-apache-http-port" title={text("apacheHttp")} value={p.state.apachePort}
            disabled={p.busy} change={value => p.change({apachePort: value})} /></If>
          <If when={!!site().nginxRewrite}>
            <View class="gap-2">
              <View class="flex-row items-center justify-between">
                <Text class={font}>Nginx Url Rewrite</Text>
                <Action id="site-clear-rewrite" label={t("clear")} disabled={p.busy} onPress={() => change({nginxRewrite: ""})} />
              </View>
              <Text testID="site-rewrite" class="rounded border border-border bg-card p-3 font-mono text-sm text-foreground select-text">{site().nginxRewrite}</Text>
            </View>
          </If>
          <If when={supportsCaddy}>
            <View class="flex-row items-center gap-3">
              <Toggle id="site-extra-web" label={text("extraWeb")} checked={additional()} disabled={p.busy}
                onChange={() => additional.set(!additional())} />
              <Text class={font}>{text("extraWeb")}</Text>
            </View>
            <If when={additional()}>
              <SiteField id="site-caddy-http-port" title={text("caddyHttp")} value={p.state.caddyPort}
                disabled={p.busy} change={value => p.change({caddyPort: value})} />
              <SiteField id="site-frankenphp-http-port" title={text("frankenphpHttp")} value={inheritedFrankenPort()}
                disabled={p.busy} change={value => p.change({frankenphpPort: value, frankenphpTouched: true})} />
              <Each of={proxies().map((_, index) => index)} key={index => index}>
                {index => <View class="gap-2 rounded border border-border p-3">
                  <SiteField id={"site-proxy-path-" + index()} title={text("proxyPath")}
                    value={proxies()[index()]?.path ?? ""} disabled={p.busy} change={path => updateProxy(index(), {path})} />
                  <SiteField id={"site-proxy-url-" + index()} title={text("proxyUrl")}
                    value={proxies()[index()]?.url ?? ""} disabled={p.busy} change={url => updateProxy(index(), {url})} />
                  <Action id={"site-proxy-remove-" + index()} label={t("remove")} disabled={p.busy}
                    onPress={() => change({reverseProxy: proxies().filter((_, i) => i !== index())})} />
                </View>}
              </Each>
              <Action id="site-proxy-add" label={text("addProxy")} disabled={p.busy || proxies().length >= 64}
                onPress={() => change({reverseProxy: [...proxies(), {path: "", url: ""}]})} />
            </If>
          </If>
          <View class="flex-row items-center gap-3">
            <Toggle id="site-tls" label={text("useSSL")} checked={site().useSsl} disabled={p.busy} onChange={() => change({useSsl: !site().useSsl})} />
            <Text class={font}>{text("useSSL")}</Text>
          </View>
          <If when={site().useSsl}>
            <If when={supportsCaddy}>
              <View class="flex-row items-center gap-3">
                <Toggle id="site-auto-tls" label={text("autoTls")} checked={!!site().autoSsl} disabled={p.busy}
                  onChange={() => change({autoSsl: !site().autoSsl})} />
                <Text class={font}>{text("autoTls")}</Text>
              </View>
            </If>
            <If when={supportsApache}><SiteField id="site-apache-https-port" title={text("apacheHttps")} value={p.state.apacheHttpsPort}
              disabled={p.busy} change={value => p.change({apacheHttpsPort: value})} /></If>
            <SiteField id="site-https-port" title={text("httpsPort")} value={httpsPort()} disabled={p.busy} change={value => p.change({httpsPort: value})} />
            <If when={supportsCaddy}>
              <SiteField id="site-caddy-https-port" title={text("caddyHttps")} value={p.state.caddyHttpsPort}
                disabled={p.busy} change={value => p.change({caddyHttpsPort: value})} />
              <SiteField id="site-frankenphp-https-port" title={text("frankenphpHttps")} value={frankenphpHttpsInput()}
                disabled={p.busy} change={value => p.change({frankenphpHttpsPort: value, frankenphpHttpsTouched: true})} />
              <If when={!site().autoSsl && Number(httpsPort()) === 0 && Number(p.state.apacheHttpsPort) === 0
                && (Number(p.state.caddyHttpsPort) > 0 || Number(frankenphpHttpsInput()) > 0)}>
                <Text class="text-sm text-muted-foreground">{text("localTls")}</Text>
              </If>
            </If>
            <If when={supportsCaddy && !!site().autoSsl} else={<View class="gap-3">
              <SiteField id="site-certificate" title={text("cert")} value={site().cert} disabled={p.busy} change={cert => change({cert})} />
              <SiteField id="site-key" title={text("key")} value={site().key} disabled={p.busy} change={key => change({key})} />
            </View>}>
              <View class="flex-row flex-wrap gap-2">
                <Action id="site-copy-local-authority" label={text("copyAuthority")} disabled={p.busy}
                  onPress={p.copyCertificateAuthority} />
                <If when={platform.os === "macos"}>
                  <Action id="site-check-trust" label={checkingTrust() ? t("loading") : text("checkTrust")}
                    disabled={p.busy || checkingTrust()} onPress={() => void checkTrust()} />
                </If>
              </View>
              <If when={!!trust()}>
                <Text testID="site-trust-result" class="text-sm text-muted-foreground" accessibilityLiveRegion="polite">
                  {text("trust." + trust())}
                </Text>
              </If>
            </If>
          </If>
          <ChoiceField fill id="site-runtime" label={text("runtime")} value={site().phpBin ?? (legacy() ? inheritedRuntime() : "static")}
            items={choices()} disabled={p.busy} onChange={selectRuntime} />
          <If when={!!legacy()}>
            <Text testID="site-legacy-php" class="select-text text-sm text-muted-foreground">{legacyLabel()}</Text>
          </If>
          <If when={!!p.versionError}>
            <Text class="select-text text-sm text-destructive">{p.versionError}</Text>
            <Action id="site-runtime-retry" label={t("retry")} onPress={p.lookup} disabled={p.busy} />
          </If>
        </View>
      </Scroll>
      <If when={!!message() || !!p.error}>
        <Text class="select-text p-3 text-sm text-destructive" accessibilityLiveRegion="assertive">{message() || p.error}</Text>
      </If>
    </View>
  </Sheet>
}
