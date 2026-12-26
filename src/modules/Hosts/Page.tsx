import { cleanup, computed, effect, openUrl, platform, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Input, Popover, Sheet, Switch, Tooltip } from "nsh/base"
import templates from "../../../contracts/php-templates.json"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import { fail } from "../../core/Notification"
import { button, Glyph, Action, ChoiceField, Empty, Field, font, IconButton, panel, confirm, Tip } from "../../components/UI"
import { t } from "../../lang"
import { SiteCells, SiteLinks, siteRows, type SiteActions } from "./SiteRows"
import { siteText as text } from "./lang"
import { hasActiveLicense } from "../../store/License"
import { LegacySiteImport, type LegacySiteActions } from "./LegacySiteImport"
import type { RewriteTarget, Site, SiteDraft, SiteList, SiteProxy, SiteBinding, SiteCertificateTrust, SiteEngine, SiteProtocol } from "./Wire"

const supportsApache = platform.os !== "windows"
const supportsCaddy = ["macos", "linux"].includes(platform.os)
const frankenphpPort = (site: SiteDraft) => site.frankenphpPort ?? site.caddyPort ?? 0
const frankenphpHttpsPort = (site: SiteDraft) => site.frankenphpHttpsPort ?? site.caddyHttpsPort ?? 0
const webPort = (site: SiteDraft, engine: SiteEngine, protocol: SiteProtocol) => {
  if (protocol === "http") return engine === "caddy" ? site.caddyPort : frankenphpPort(site)
  return engine === "caddy" ? site.caddyHttpsPort : frankenphpHttpsPort(site)
}

export interface Draft {
  park?: boolean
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
  mapped: boolean
  actions?: SiteActions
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
  quick(revision: string, id: string, site: SiteDraft): Promise<boolean>
  edit(site?: Site): void
  close(): void
  save(site: SiteDraft, park?: boolean): void
  remove(site: Site): void
  apply(): void
  change(patch: Partial<Draft>): void
  openLicense?: () => void
  siteBindings(): Promise<SiteBinding[]>
  siteUrl(binding: SiteBinding): Promise<string | null>
  openTemplates?(target?: RewriteTarget): void
  copyCertificateAuthority(): void
  siteCertificateTrust(): Promise<SiteCertificateTrust>
  refresh(): void
}

export function AddSite(p: { id: string; total: number; disabled: boolean; add(): void; openLicense?: () => void }) {
  const licensed = signal<boolean | undefined>(undefined)
  let generation = 0
  cleanup(() => { generation++ })
  effect(() => {
    const request = ++generation
    if (p.total < 3) return
    licensed.set(undefined)
    void hasActiveLicense().then(
      active => { if (request === generation) licensed.set(active) },
      error => { if (request === generation) { licensed.set(false); fail(error) } },
    )
  })
  const locked = () => p.total >= 3 && licensed() === false
  return <Button testID={p.id} class={button + " h-8 flex-row gap-2 items-center px-5 border border-border"}
    accessibilityLabel={text(locked() ? "licenseTips" : "add")}
    disabled={p.disabled || (p.total >= 3 && licensed() === undefined)}
    tooltip={<Tooltip placement="right" class="rounded bg-popover border border-border p-3">
      <Text class={font}>{text(locked() ? "licenseTips" : "add")}</Text>
    </Tooltip>}
    onPress={() => locked() ? p.openLicense?.() : p.add()}>
    <If when={locked()}><Glyph name="lock" size={16} /></If>
    <Text class={font}>{text("add")}</Text>
  </Button>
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
  const importOpen = signal(false)
  const folded = signal(new Set<string>())
  const rows = computed(() => siteRows(p.snapshot?.items ?? [], search(), folded()))
  const toggle = (id: string) => {
    const next = new Set(folded())
    if (next.has(id)) next.delete(id)
    else next.add(id)
    folded.set(next)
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
  // Host/ListTable.vue siteName (#700). Retain the managed server binding check.
  const primary = (site: Site) => {
    const tls = !!(site.useSsl && site.cert && site.key)
    const scheme = tls ? "https" : "http"
    const port = tls ? site.httpsPort : site.httpPort
    const apachePort = tls ? site.apacheHttpsPort : site.apachePort
    const apacheFirst = !p.nginxRunning && p.apacheRunning && !!apachePort
    const engine = p.nginxRunning || p.apacheRunning ? undefined
      : p.caddyRunning ? "caddy" : p.frankenphpRunning ? "frankenphp" : undefined
    const managed = engine && webPort(site, engine, scheme) ? engine : undefined
    const selected = managed ? webPort(site, managed, scheme) : apacheFirst ? apachePort : port
    return {
      // ListTable.vue uses this condition only for the link icon's active class.
      active: p.mapped && (p.nginxRunning || p.apacheRunning || p.caddyRunning || p.frankenphpRunning),
      prefix: scheme + "://",
      suffix: selected && selected !== (tls ? 443 : 80) ? ":" + selected : "",
      enabled: managed ? !!binding(site, managed, scheme) : !!selected && (!apacheFirst || selected >= 1024),
      visit: () => managed ? void visitBound(site, managed, scheme) : visit(site, tls, selected),
    }
  }
  return <View class={panel}>
    <View class="flex-row flex-wrap items-center gap-3 border-b border-border p-3">
      {p.selector ? p.selector() : <Text class="text-base font-semibold text-foreground">{text("title")}</Text>}
      <View class="flex-1" />
      <IconButton id="site-refresh" name="icon_refresh" label={t("refresh")} disabled={p.busy} onPress={p.refresh} />
      <If when={!!p.snapshot?.items.some(site => !site.legacyReview) && !p.snapshot?.applyError}>
        <Action id="site-apply" label={text(multiple() ? "applyServers" : "apply")} disabled={p.busy} onPress={p.apply} />
      </If>
      <View class="flex-row items-center gap-1">
        <AddSite id="site-add" total={p.snapshot?.total ?? p.snapshot?.items.length ?? 0}
          disabled={p.busy || !p.snapshot} add={() => p.edit()} openLicense={p.openLicense} />
        <If when={!!p.createProject || !!p.legacyImport}>
          <SiteMenu project={p.createProject} importSites={p.legacyImport ? () => importOpen.set(true) : undefined}
            disabled={p.busy || !!p.draft || !p.snapshot} />
        </If>
      </View>
    </View>
    <View class="flex-row items-center gap-2 border-b border-border px-3 py-2">
      <View class="flex-[2] flex-row items-center gap-2">
        <Text class={font}>{text("title")}</Text>
        <View class="min-w-0 flex-1 max-w-[220px]">
          <Field id="site-search" value={search()} placeholder={text("search")} onChange={search.set} />
        </View>
      </View>
      <Text class={font + " w-[98px] text-center"}>{text("phpVersion")}</Text>
      <Text class={font + " flex-1"}>{text("mark")}</Text>
      <Text class={font + (windowSize().width >= 980 ? " w-[216px] text-center" : "")}>{text("actions")}</Text>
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
      <If when={rows().length > 0} else={
        <Empty label={!p.snapshot ? (p.error || t("loading")) : text(search() ? "noMatch" : "empty")} />
      }>
        <Each of={rows()} key={row => row.site.id}>{row => <View testID={"site-row-" + row().site.id}
          class="min-h-[59px] flex-row flex-wrap items-center gap-3 border-b border-border px-3 py-2">
          <SiteCells row={row()} actions={p.actions} primary={primary(row().site)} snapshot={p.snapshot!} busy={p.busy}
            folded={folded().has(row().site.id)} toggle={() => toggle(row().site.id)}
            versions={p.versions} lookup={p.lookup} save={p.quick} />
          <View class="flex-row flex-wrap items-center gap-2">
            <If when={!row().site.legacyReview}><SiteLinks site={row().site} /></If>
            <Action id={"site-edit-" + row().site.id} label={text("editAction")} disabled={p.busy} onPress={() => p.edit(row().site)} />
            <Action id={"site-remove-" + row().site.id} label={t("remove")} disabled={p.busy} onPress={() => p.remove(row().site)} />
          </View>
          <If when={!row().site.legacyReview}>
            <View class="w-full flex-row flex-wrap items-center gap-2">
              <Action id={"site-http-" + row().site.id} label={"HTTP " + row().site.httpPort} onPress={() => visit(row().site)} />
              <If when={row().site.useSsl && row().site.httpsPort > 0}><Action id={"site-https-" + row().site.id}
                label={"HTTPS " + row().site.httpsPort} onPress={() => visit(row().site, true)} /></If>
              <If when={supportsApache && !!row().site.apachePort}><Action id={"site-apache-http-" + row().site.id}
                label={"Apache HTTP " + row().site.apachePort} disabled={row().site.apachePort! < 1024} onPress={() => visit(row().site, false, row().site.apachePort)} /></If>
              <If when={supportsApache && row().site.useSsl && !!row().site.apacheHttpsPort}><Action id={"site-apache-https-" + row().site.id}
                label={"Apache HTTPS " + row().site.apacheHttpsPort} disabled={row().site.apacheHttpsPort! < 1024} onPress={() => visit(row().site, true, row().site.apacheHttpsPort)} /></If>
              <If when={supportsCaddy && (row().site.caddyPort ?? 0) >= 1024}>
                <Action id={"site-caddy-http-" + row().site.id} label={"Caddy HTTP " + row().site.caddyPort}
                  disabled={!p.caddyRunning || !binding(row().site, "caddy", "http")} onPress={() => void visitBound(row().site, "caddy", "http")} />
              </If>
              <If when={supportsCaddy && frankenphpPort(row().site) >= 1024}>
                <Action id={"site-frankenphp-http-" + row().site.id} label={"FrankenPHP HTTP " + frankenphpPort(row().site)}
                  disabled={!p.frankenphpRunning || !binding(row().site, "frankenphp", "http")} onPress={() => void visitBound(row().site, "frankenphp", "http")} />
              </If>
              <If when={supportsCaddy && row().site.useSsl && (row().site.caddyHttpsPort ?? 0) >= 1024}>
                <Action id={"site-caddy-https-" + row().site.id} label={"Caddy HTTPS " + row().site.caddyHttpsPort}
                  disabled={!p.caddyRunning || !binding(row().site, "caddy", "https")} onPress={() => void visitBound(row().site, "caddy", "https")} />
              </If>
              <If when={supportsCaddy && row().site.useSsl && frankenphpHttpsPort(row().site) >= 1024}>
                <Action id={"site-frankenphp-https-" + row().site.id} label={"FrankenPHP HTTPS " + frankenphpHttpsPort(row().site)}
                  disabled={!p.frankenphpRunning || !binding(row().site, "frankenphp", "https")} onPress={() => void visitBound(row().site, "frankenphp", "https")} />
              </If>
            </View>
          </If>
        </View>}</Each>
      </If>
    </Scroll>
    <If when={importOpen() && !!p.legacyImport}>
      <LegacySiteImport actions={p.legacyImport!} close={() => importOpen.set(false)} />
    </If>
    <If when={!!p.draft}>
      <Editor state={p.draft!} busy={p.busy} error={p.error} versions={p.versions} versionError={p.versionError}
        lookup={p.lookup} close={p.close} save={p.save} change={p.change}
        openTemplates={p.openTemplates} copyCertificateAuthority={p.copyCertificateAuthority} siteCertificateTrust={p.siteCertificateTrust} />
    </If>
  </View>
}

const group = "rounded-lg bg-form-panel p-5"
const heading = "text-[15px] font-semibold text-foreground"
const line = "h-[42px] min-w-0 text-base text-foreground placeholder:text-muted-foreground dark:placeholder:text-form-line "
const normal = "border-b border-form-line hover:border-b-2 focus:border-b-2 focus:border-success"
const rewriteOptions = Object.entries(templates).flatMap(([title, template]) =>
  "rewrite" in template && template.rewrite ? [{ title, value: template.rewrite }] : [])

function SiteLine(p: { id: string; value: string; placeholder: string; label?: string; disabled: boolean
  invalid?: boolean; change(value: string): void }) {
  return <Input testID={p.id} accessibilityLabel={p.label ?? p.placeholder} value={p.value}
    autoCapitalize="none" autoCorrect={false} readonly={p.disabled} placeholder={p.placeholder}
    class={line + (p.invalid ? "border-b-2 border-form-error" : normal)} onChange={({value}) => p.change(value)} />
}

function Setting(p: {id: string; label: string; checked: boolean; disabled: boolean; hint?: string; change(): void}) {
  return <View class="h-8 flex-row items-center justify-between">
    <View class="min-w-0 flex-1 flex-row items-center gap-[5px] mr-5">
      <Text class={p.id === "site-park" ? "shrink text-base text-foreground" : heading}>{p.label}</Text>
      <If when={!!p.hint}><View tooltip={<Tip text={p.hint!} fileTool />}><Glyph name="Question" size={12} /></View></If>
    </View>
    <Switch testID={p.id} accessibilityLabel={p.label} checked={p.checked} onChange={p.change}
      disabled={p.disabled} class="justify-center disabled:opacity-50"
      trackClass="h-5 w-10 p-0.5 rounded-full bg-form-switch-off checked:bg-primary transition-colors"
      thumbClass="size-4 rounded-full bg-knob transition-transform checked:translate-x-5" />
  </View>
}

function SitePath(p: { id: string; placeholder: string; value: string; disabled: boolean; invalid?: boolean
  change(value: string): void; choose(): void }) {
  const focused = signal(false)
  return <View class="flex-row items-end">
    <View class="min-w-0 flex-1">
      <Input testID={"site-"+p.id} accessibilityLabel={p.placeholder} placeholder={p.placeholder} readonly={p.disabled}
        value={p.value} onChange={({value}) => p.change(value)} autoCorrect={false} autoCapitalize="none"
        onFocus={() => focused.set(true)} onBlur={() => focused.set(false)}
        class={line+(p.invalid ? "border-b-2 border-form-error" : normal)+(!focused() && p.value ? " opacity-0" : "")} />
      <If when={!focused() && !!p.value}>
        <View class={"pointer-events-none absolute inset-0 justify-center "+normal}>
          <Text class="text-base text-foreground" style={{numberOfLines:1,textOverflow:"ellipsis"}}>{p.value}</Text>
        </View>
      </If>
    </View>
    <Button class={button + " size-[18px] ml-[30px]"} testID={"site-choose-"+p.id}
      accessibilityLabel={text(p.id === "root" ? "choose" : "chooseFile")} disabled={p.disabled} onPress={p.choose}>
      <Glyph name="folder" size={18} success />
    </Button>
  </View>
}

function RewriteOpen(p: {name: string; disabled: boolean; open: NonNullable<PageProps["openTemplates"]>}) {
  const menu = signal(false)
  const editors = ["VSCode","PhpStorm","WebStorm","Sublime Text"] as const
  return <View class="flex-row h-6">
    <Button testID="site-rewrite-reveal" disabled={p.disabled} onPress={() => p.open({name:p.name})}
      class="w-[55px] items-center justify-center rounded-l border border-form-border bg-card hover:bg-accent">
      <Text class="text-xs text-foreground">{text("open")}</Text>
    </Button>
    <Popover placement="bottom" align="end" offset={6} open={menu()} onOpenChange={e => menu.set(e.open)}
      popupClass="rounded bg-popover py-1 border border-border shadow-md"
      trigger={<Button testID="site-rewrite-editors" disabled={p.disabled} accessibilityLabel={text("open")}
        class="w-[31px] h-6 items-center justify-center rounded-r border-y border-r border-form-border bg-card hover:bg-accent">
        <View class="size-[7px] -mt-1 rotate-45 border-b border-r border-foreground" />
      </Button>}>
      <Each of={editors.slice()} key={editor => editor}>
        {editor => <Button class="h-8 px-4 justify-center hover:bg-accent"
          onPress={() => { menu.set(false); p.open({name:p.name,editor:editor()}) }}>
          <Text class={font}>{editor()}</Text>
        </Button>}
      </Each>
    </Popover>
  </View>
}

export function Editor(p: Pick<PageProps, "busy" | "error" | "versions" | "versionError" | "lookup" | "close" | "save" | "change" | "openTemplates" | "copyCertificateAuthority" | "siteCertificateTrust"> & { state: Draft }) {
  const site = () => p.state.site
  const httpPort = () => p.state.httpPort
  const httpsPort = () => p.state.httpsPort
  const frankenphpHttpsInput = () => p.state.frankenphpHttpsTouched || site().frankenphpHttpsPort !== undefined
    ? p.state.frankenphpHttpsPort : p.state.caddyHttpsPort
  const choosing = signal(false)
  const checkingTrust = signal(false)
  const trust = signal<SiteCertificateTrust | undefined>(undefined)
  const message = signal("")
  const submitted = signal(false)
  const park = () => !!p.state.park
  const invalid = signal("")
  const distinct = !!p.state.id && (
    [p.state.apachePort,p.state.caddyPort,p.state.frankenphpPort].some(v => Number(v) !== Number(httpPort())) ||
    [p.state.apacheHttpsPort,p.state.caddyHttpsPort,p.state.frankenphpHttpsPort].some(v => Number(v) !== Number(httpsPort())))
  const advanced = signal(distinct)
  const touched = new Set<string>()
  const extraHttp = ["apachePort","caddyPort","frankenphpPort"] as const
  const extraTls = ["apacheHttpsPort","caddyHttpsPort","frankenphpHttpsPort"] as const
  const linked = new Set([...extraHttp,...extraTls].filter(key => !distinct && Number(p.state[key]) > 0))
  const primary = (tls: boolean, value: string): Partial<Draft> => {
    const patch: Partial<Draft> = tls ? {httpsPort:value} : {httpPort:value}
    // Preserve inactive engines in the private Rust registry. Enabled ports
    // follow the primary until an explicit advanced edit, as in Host #700.
    for (const key of tls ? extraTls : extraHttp) {
      if (linked.has(key) && !touched.has(key)) patch[key] = value
    }
    if (patch.frankenphpPort !== undefined && site().frankenphpPort !== undefined) patch.frankenphpTouched = true
    if (patch.frankenphpHttpsPort !== undefined && site().frankenphpHttpsPort !== undefined) patch.frankenphpHttpsTouched = true
    return patch
  }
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
  const siteUrl = (name: string) => URL.parse(name.includes("http") ? name : "https://" + name)
  const changeName = (name: string) => {
    // Host/Edit.vue #700: changing a pasted port drives the primary HTTP port.
    // A later explicit port edit must survive save.
    const port = siteUrl(name.trim())?.port
    p.change({site: {...site(), name}, ...(port ? primary(false,port) : {})})
  }
  const choose = async (field: "root" | "cert" | "key") => {
    if (choosing() || p.busy) return
    choosing.set(true)
    try {
      const path = await (field === "root" ? FlyEnv.chooseProjectDirectory() : FlyEnv.chooseProjectLaunchFile())
      if (mounted && path !== null) change({ [field]: path })
    } catch (error) {
      if (mounted) fail(error)
    } finally {
      if (mounted) choosing.set(false)
    }
  }
  const save = () => {
    submitted.set(true)
    invalid.set("")
    message.set("")
    const host = siteUrl(site().name.trim())
    if (!host?.hostname) {
      invalid.set("name")
      message.set(text("invalidHost"))
      return
    }
    const parse = (value: string) => /^\d+$/.test(value) && Number(value) >= 1 && Number(value) <= 65535
    const otherTls = (supportsApache && Number(p.state.apacheHttpsPort) > 0)
      || (supportsCaddy && (Number(p.state.caddyHttpsPort) > 0 || Number(frankenphpHttpsInput()) > 0))
    const emptyNginxTls = !httpsPort() || httpsPort() === "0"
    if (!parse(httpPort()) || (site().useSsl && !parse(httpsPort()) && !(emptyNginxTls && otherTls))) {
      invalid.set(!parse(httpPort()) ? "httpPort" : "httpsPort")
      message.set(text("ports"))
      return
    }
    for (const key of ["apachePort","apacheHttpsPort"] as const) {
      const value = p.state[key], old = site()[key]
      if (value && (!parse(value) || (Number(value) < 1024 && Number(value) !== old))) {
        invalid.set(key)
        message.set(text("apachePorts"))
        return
      }
    }
    for (const [key, value, stored] of [
      ["caddyPort", p.state.caddyPort, site().caddyPort], ["frankenphpPort", inheritedFrankenPort(), frankenphpPort(site())],
      ["caddyHttpsPort", p.state.caddyHttpsPort, site().caddyHttpsPort], ["frankenphpHttpsPort", frankenphpHttpsInput(), frankenphpHttpsPort(site())],
    ] as const) {
      if (value && (!parse(value) || (Number(value) < 1024 && Number(value) !== stored))) {
        invalid.set(key)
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
      ...site(), ...enginePorts, name: host.hostname, alias: site().alias.trim(), root: site().root.trim(),
      ...(site().details?.mark !== undefined ? {details:{...site().details, mark:site().details!.mark!.trim()}} : {}),
      ...(supportsApache ? {apachePort: Number(p.state.apachePort), apacheHttpsPort: Number(p.state.apacheHttpsPort)} : {}),
      httpPort: Number(httpPort()), httpsPort: parse(httpsPort()) ? Number(httpsPort()) : 0,
    },park())
  }
  const requiresPair = () => submitted() && (Number(httpsPort()) > 0 || Number(p.state.apacheHttpsPort) > 0 || !!site().cert || !!site().key)
  const title = () => text(p.state.id ? "formEdit" : "formAdd")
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
    ...p.versions.map(item => ({value: item.bin, title: item.version.split(".").slice(0,2).join(".")})),
    ...(site().phpBin && !p.versions.some(item => item.bin === site().phpBin)
      ? [{value: site().phpBin!, title: site().phpBin!}] : []),
  ]
  const portRow = (key: "httpPort"|"httpsPort"|"caddyPort"|"apachePort"|"frankenphpPort"|
    "caddyHttpsPort"|"apacheHttpsPort"|"frankenphpHttpsPort", id: string, label: string, tls: boolean) =>
    <View class="mb-5 flex-row items-end gap-10">
      <Text class="w-[100px] text-base text-foreground">{label}</Text>
      <View class="min-w-0 flex-1"><SiteLine id={"site-"+id+(tls ? "https" : "http")+"-port"}
        label={label + (tls ? " HTTPS" : " HTTP")} placeholder={tls ? "Default: 443" : "Default: 80"}
        value={(key === "frankenphpPort" ? inheritedFrankenPort() : key === "frankenphpHttpsPort" ? frankenphpHttpsInput() : p.state[key])
          || (p.state.id && !touched.has(key) && key !== "httpPort" && key !== "httpsPort" ? "0" : "")}
        disabled={p.busy} invalid={invalid() === key} change={value => {
          invalid.set("")
          if (!advanced()) return p.change(primary(tls,value))
          touched.add(key)
          p.change({[key]:value,...(key === "frankenphpPort" ? {frankenphpTouched:true} :
            key === "frankenphpHttpsPort" ? {frankenphpHttpsTouched:true} : {})})
        }} /></View>
    </View>
  const ports = (tls: boolean) => <>
    {portRow(tls ? "httpsPort" : "httpPort","",advanced() ? "Nginx" : text("formPort"),tls)}
    <If when={advanced()}>
      <If when={supportsCaddy}>{portRow(tls ? "caddyHttpsPort" : "caddyPort","caddy-","Caddy",tls)}</If>
      <If when={supportsApache}>{portRow(tls ? "apacheHttpsPort" : "apachePort","apache-","Apache",tls)}</If>
      <If when={supportsCaddy}>{portRow(tls ? "frankenphpHttpsPort" : "frankenphpPort","frankenphp-","FrankenPHP",tls)}</If>
    </If>
  </>
  const togglePark = async () => {
    if (park()) { p.change({park:false}); return }
    if (await confirm(text("warning"),text("formParkConfirm")) && mounted) p.change({park:true})
  }
  const label = "h-[66.5px] px-[10px] flex-row items-center justify-between"
  const hint = "placeholder:text-muted-foreground dark:placeholder:text-form-line"
  return <Sheet open side="right" onOpenChange={event => {
      if (!event.open && event.reason !== "backdropPress" && event.reason !== "pressOutside" && !p.busy) p.close()
    }} accessibilityLabel={title()} backdropClass="bg-black/50" popupClass="bg-form-surface shadow-lg"
    popupStyle={{width:Math.min(500,windowSize().width)}}>
    <View class="min-h-0 flex-1">
      <View class="h-[55px] shrink-0 flex-row items-center justify-between bg-form-nav pl-3 pr-5">
        <Button testID="site-cancel" accessibilityLabel={t("close")} disabled={p.busy} onPress={p.close}
          class="flex-row items-center gap-3 py-[6px] active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring">
          <View class="size-6 items-center justify-center"><Glyph name="close" size={15} /></View>
          <Text class="text-base text-black dark:text-foreground">{title()}</Text>
        </Button>
        <Button testID="site-save" onPress={save} disabled={p.busy}
          class={button+" h-8 flex-row gap-1 border border-form-border bg-card px-[15px]"}>
          <If when={p.busy}><Glyph name="icon_refresh" spinning size={14} /></If>
          <Text class="text-sm font-medium text-foreground">{t("save")}</Text>
        </Button>
      </View>
      <Scroll testID="site-edit-scroll" class="min-h-0 flex-1">
        <View class="p-3">
          <View class={group}>
            <SiteLine id="site-name" value={site().name} placeholder={text("formPlaceholderName")} disabled={p.busy}
              invalid={invalid() === "name"} change={value => { invalid.set(""); changeName(value) }} />
            <Input testID="site-alias" multiline accessibilityLabel={text("aliases")} placeholder={text("formPlaceholderAlias")}
              class={"mt-10 h-[120px] rounded-lg border border-form-line p-[10px] text-base leading-[26px] text-foreground hover:border-2 focus:border-2 focus:border-success "+hint}
              autoCapitalize="none" autoCorrect={false} readonly={p.busy} value={site().alias} onChange={({value}) => change({alias:value})} />
            <View class="mt-[15px] mb-[10px]">
              <SiteLine id="site-mark" placeholder={text("mark")} value={site().details?.mark ?? ""} disabled={p.busy}
                change={mark => change({details:{...site().details, mark}})} />
            </View>
            <View class="my-5">
              <SitePath id="root" invalid={submitted() && !site().root.trim()} placeholder={text("formPlaceholderRootPath")} value={site().root}
                disabled={p.busy || choosing()} change={root => change({root})} choose={() => void choose("root")} />
            </View>
            <View class="mt-[15px]"><Setting id="site-park" label={text("formParkTitle")} hint={text("formParkTips")}
              checked={park()} disabled={p.busy} change={() => void togglePark()} /></View>
          </View>
          <View class={label}><Text class={heading}>{text("formPhpVersion")}</Text></View>
          <View class={group}>
            <ChoiceField dropdown fill id="site-runtime" label={text("runtime")}
              value={site().phpBin ?? (legacy() ? inheritedRuntime() : p.state.runtimeTouched ? "static" : "")} placeholder={text("formSelectPhpVersion")}
              items={choices()} disabled={p.busy} onChange={selectRuntime} />
            <If when={!!legacy()}>
              <Text testID="site-legacy-php" class="select-text text-sm text-muted-foreground">{legacyLabel()}</Text>
            </If>
            <If when={!!p.versionError}>
              <Text class="select-text text-sm text-destructive">{p.versionError}</Text>
              <Action id="site-runtime-retry" label={t("retry")} onPress={p.lookup} disabled={p.busy} />
            </If>
          </View>
          <View class={label}>
            <Text class={heading}>{text("formPort")}</Text>
            <Button testID="site-extra-web" class={button+" px-1 h-7"} disabled={p.busy} onPress={() => advanced.set(!advanced())}>
              <Text class={font}>{text(advanced() ? "formPortSimple" : "formPortAdvanced")}</Text>
            </Button>
          </View>
          <View class={group}>{ports(false)}</View>
          <View class={label}><Text class={heading}>{text("formHostSSL")}</Text></View>
          <View class={group}>
            <Setting id="site-tls" label="SSL" checked={site().useSsl} disabled={p.busy} change={() => change({useSsl: !site().useSsl})} />
            <If when={site().useSsl}>
              <If when={supportsCaddy}>
                <View class="mt-3"><Setting id="site-auto-tls" label={text("formAutoSSL")} hint={text("formSslTips")} checked={!!site().autoSsl}
                  disabled={p.busy} change={() => change({autoSsl: !site().autoSsl})} /></View>
              </If>
              <If when={!supportsCaddy || !site().autoSsl} else={<View class="mt-3 gap-2">
                <View class="flex-row flex-wrap gap-2">
                  <Action id="site-copy-local-authority" label={text("copyAuthority")} disabled={p.busy} onPress={p.copyCertificateAuthority} />
                  <If when={platform.os === "macos"}>
                    <Action id="site-check-trust" label={checkingTrust() ? t("loading") : text("checkTrust")}
                      disabled={p.busy || checkingTrust()} onPress={() => void checkTrust()} />
                  </If>
                </View>
                <If when={!!trust()}><Text testID="site-trust-result" class="text-sm text-muted-foreground" accessibilityLiveRegion="polite">
                  {text("trust." + trust())}
                </Text></If>
              </View>}>
                <View class="mt-5"><SitePath id="certificate" invalid={requiresPair() && !site().cert} placeholder="cert" value={site().cert} disabled={p.busy || choosing()}
                  change={cert => change({cert})} choose={() => void choose("cert")} /></View>
                <View class="my-5"><SitePath id="key" invalid={requiresPair() && !site().key} placeholder="cert key" value={site().key} disabled={p.busy || choosing()}
                  change={key => change({key})} choose={() => void choose("key")} /></View>
                <If when={supportsCaddy && !Number(httpsPort()) && !Number(p.state.apacheHttpsPort)
                  && (Number(p.state.caddyHttpsPort) > 0 || Number(frankenphpHttpsInput()) > 0)}>
                  <Text class="text-sm text-muted-foreground">{text("localTls")}</Text>
                </If>
              </If>
              <View class="my-5 h-[23px] justify-center"><Text class={heading}>Port</Text></View>
              {ports(true)}
            </If>
          </View>
          <View class={label}>
            <View class="flex-row items-center gap-[5px]"><Text class={heading}>Nginx Url Rewrite</Text>
              <View tooltip={<Tip text={text("formNginxRewriteTips")} fileTool />}><Glyph name="Question" size={12} /></View>
            </View>
            <View class="flex-row gap-2 items-center">
              <If when={!!site().nginxRewrite}><Action id="site-clear-rewrite" label={t("clear")} disabled={p.busy}
                onPress={() => change({nginxRewrite:""})} /></If>
              <If when={platform.os === "macos" && !!p.openTemplates}>
                <RewriteOpen name={site().name} open={p.openTemplates!} disabled={p.busy} />
              </If>
            </View>
          </View>
          <View class={group}>
            <View class="flex-row items-center gap-3">
              <View class="min-w-0 flex-1"><ChoiceField dropdown fill id="site-template" label={text("formCommonTemplates")}
                value={rewriteOptions.find(option => option.value === site().nginxRewrite)?.title ?? ""} placeholder={text("formCommonTemplates")}
                items={rewriteOptions.map(({title}) => ({title,value:title}))} disabled={p.busy}
                onChange={title => change({nginxRewrite:rewriteOptions.find(option => option.title === title)?.value})} /></View>
              <If when={platform.os === "macos" && !!p.openTemplates}>
                <IconButton id="site-templates-directory" fileTool name="folder" label={text("formCommonTemplates")} disabled={p.busy} onPress={() => p.openTemplates?.()} />
              </If>
            </View>
            <Scroll class="h-[200px] mt-5 rounded-lg border border-form-line bg-transparent">
              <Text testID="site-rewrite" class="p-[10px] select-text text-sm font-mono text-foreground">{site().nginxRewrite ?? ""}</Text>
            </Scroll>
          </View>
          <If when={supportsCaddy}>
            <View class={label}><Text class={heading}>{text("formReverseProxy")}</Text>
              <IconButton id="site-proxy-add" name="Plus" label={text("addProxy")} disabled={p.busy || proxies().length >= 64}
                onPress={() => change({reverseProxy:[{path:"/",url:"http://127.0.0.1:3000"},...proxies()]})} />
            </View>
            <View class={group+" gap-3"}>
              <If when={!proxies().length}><Text class="self-center text-base text-foreground">{text("formNone")}</Text></If>
              <Each of={proxies().map((_,index) => index)} key={index => index}>
                {index => <View class="flex-row items-center gap-2">
                  <IconButton name="Delete" id={"site-proxy-remove-"+index()} label={t("remove")} disabled={p.busy}
                    onPress={() => change({reverseProxy:proxies().filter((_,i) => i !== index())})} />
                  <View class="h-8 w-28 ml-2"><Field id={"site-proxy-path-"+index()} placeholder={text("proxyPath")}
                    value={proxies()[index()]?.path ?? ""} disabled={p.busy} onChange={path => updateProxy(index(),{path})} /></View>
                  <Field id={"site-proxy-url-"+index()} placeholder={text("proxyUrl")}
                    value={proxies()[index()]?.url ?? ""} disabled={p.busy} onChange={url => updateProxy(index(),{url})} />
                </View>}
              </Each>
            </View>
          </If>
          <View class="h-10" />
        </View>
      </Scroll>
      <If when={!!message() || !!p.error}>
        <Text class="select-text p-3 text-sm text-destructive" accessibilityLiveRegion="assertive">{message() || p.error}</Text>
      </If>
    </View>
  </Sheet>
}
