import { cleanup, computed, Scroll, signal, Text, View, windowSize } from "nsh"
import { Sheet } from "nsh/base"
import { Action, confirm, font, Glyph, IconButton } from "../../components/UI"
import { SiteRefresh } from "../../components/SiteTable"
import { BackendError } from "../../bridge"
import { t } from "../../lang"
import { formGroup, formHeading, Setting } from "../../components/SiteForm"
import { siteText as text } from "./lang"
import type { SiteDnsRequest, SiteDnsStatus, SiteResolver } from "./Wire"

type Reveal = (rule: SiteResolver) => Promise<boolean>

export interface SiteDnsActions {
  status(): Promise<SiteDnsStatus>
  configure(request: SiteDnsRequest): Promise<SiteDnsStatus>
  install(): Promise<SiteDnsStatus>
  state?(): SiteDnsStatus | undefined
}

export function dnsPending(state: SiteDnsStatus) {
  if (state.error) return true
  if (!state.enabled || !state.domains.length) return state.running || state.installed.length > 0
  const installed = new Set(state.installed)
  return !state.running || !!state.conflicts.length || installed.size !== state.domains.length
    || state.domains.some(domain => !installed.has(domain))
}

export function SiteDns(p: { actions: SiteDnsActions; reveal: Reveal; close(): void }) {
  const status = signal<SiteDnsStatus | undefined>(undefined)
  const loading = signal(false)
  const saving = signal(false)
  const error = signal("")
  const busy = () => loading() || saving()
  let mounted = true
  cleanup(() => { mounted = false })

  const receive = (next: SiteDnsStatus) => {
    if (!mounted) return
    status.set(next)
  }
  const report = (reason: unknown) => {
    if (mounted) error.set(reason instanceof Error ? reason.message : String(reason))
  }
  const load = async () => {
    if (busy()) return
    loading.set(true)
    error.set("")
    status.set(undefined)
    try { receive(await p.actions.status()) }
    catch (cause) { report(cause) }
    finally { if (mounted) loading.set(false) }
  }
  const execute = async (action: () => Promise<SiteDnsStatus>, detail?: string) => {
    if (busy()) return
    saving.set(true)
    error.set("")
    try {
      if ((detail && !await confirm(text("dns"), detail)) || !mounted) return
      receive(await action())
    } catch (cause) {
      const latest = p.actions.state?.()
      if (latest) receive(latest)
      report(cause)
    } finally {
      if (mounted) saving.set(false)
    }
  }
  const apply = (change: Partial<Omit<SiteDnsRequest, "revision">>) => {
    const current = status()
    if (!current) return
    const { enabled, ipv6, writeHosts, revision } = { ...current, ...change }
    return execute(() => p.actions.configure({ enabled, ipv6, writeHosts, revision }))
  }
  const close = () => { if (!saving()) p.close() }
  const pending = () => {
    const s = status()
    return !!s && (s.enabled || s.writeHosts || s.running || !!s.installed.length) && dnsPending(s)
  }
  function Install() {
    return <View class="flex-row">
      <Action id="site-helper-install" label={text("helperInstall")} disabled={busy()}
        onPress={() => void execute(p.actions.install, text("helperConfirm"))} />
    </View>
  }
  void load()
  return <Sheet open side="right" accessibilityLabel={text("dns")}
    backdropClass="bg-overlay" popupClass="bg-form-surface shadow-lg" popupStyle={{ width: Math.min(480, windowSize().width - 20) }}
    onOpenChange={event => { if (!event.open) close() }}>
    <View class="min-h-0 flex-1">
      <View class="h-[55px] shrink-0 flex-row items-center gap-3 bg-form-nav pl-3 pr-5">
        <IconButton name="close" id="site-dns-close" label={t("close")} disabled={saving()} onPress={close} />
        <Text role="header" class="flex-1 text-base font-semibold text-foreground">{text("dns")}</Text>
        <SiteRefresh id="site-dns-refresh" loading={loading()} disabled={busy()} refresh={() => void load()} />
      </View>
      <Scroll testID="site-dns-scroll" class="min-h-0 flex-1"><View class="gap-5 px-4 py-5">
        <If when={!!status()}>
          <View class={formGroup + " gap-3 p-4"}>
            <View class="flex-row items-center gap-3">
              <View class="size-10 items-center justify-center rounded-lg bg-site-control" importantForAccessibility="no-hide-descendants">
                <Glyph name="dns2" size={24} active={status()?.running} />
              </View>
              <View class="min-w-0 flex-1 gap-1">
                <Text testID="site-dns-state" accessibilityLiveRegion="polite" class="text-base font-semibold text-foreground">
                  {text(status()?.running ? "dnsRunning" : "dnsStopped")}
                </Text>
                <Text testID="site-dns-endpoint" class="select-text font-mono text-sm text-foreground">127.0.0.1:{status()?.port}</Text>
              </View>
              <View class="shrink flex-row items-center gap-2">
                <View class={status()?.available ? "size-2 rounded-full bg-success" : "size-2 rounded-full bg-warning"} />
                <Text testID="site-helper-state" class={"shrink " + font}>{text(status()?.available ? "helperReady" : "helperUnavailable")}</Text>
              </View>
            </View>
            <If when={status()?.helper === "outdated" || status()?.helper === "otherRoot"}>
              <Text class={font}>{text(status()?.helper === "outdated" ? "helperOutdated" : "helperOtherRoot")}</Text>
            </If>
            <If when={!status()?.available}><Install /></If>
          </View>
        </If>
        <If when={!!error() || !!status()?.error || pending()}>
          <View class="gap-2">
            <If when={!!status()?.error}>
              <Text class="select-text text-sm text-destructive" accessibilityLiveRegion="assertive">{status()?.error}</Text>
            </If>
            <If when={!!error() && error() !== status()?.error}>
              <Text testID="site-dns-error" accessibilityLiveRegion="assertive" class="select-text text-sm text-destructive">{error()}</Text>
            </If>
            <If when={!status() && !loading()}><Install /></If>
            <If when={pending()}><View class="flex-row">
              <Action id="site-dns-sync" label={text(status()?.enabled ? "dnsSync" : status()?.running || status()?.installed.length ? "dnsRemove" : "syncHosts")}
                disabled={busy()} onPress={() => void apply({})} />
            </View></If>
          </View>
        </If>
        <If when={!!status()}>
          <View class="gap-3">
            <Text role="header" class={formHeading}>{text("dnsSettings")}</Text>
            <View class={formGroup + " px-4"}>
              <View class="py-2.5">
                <Setting id="site-write-hosts" regular label={text("writeHosts")} checked={!!status()?.writeHosts}
                  disabled={busy()} change={() => void apply({ writeHosts: !status()!.writeHosts })} />
              </View>
              <View class="border-t border-form-border py-2.5">
                <Setting id="site-dns-enable" regular label={text("dnsEnable")} checked={!!status()?.enabled}
                  disabled={busy()} change={() => void apply({ enabled: !status()!.enabled })} />
              </View>
              <If when={!!status()?.enabled || !!status()?.writeHosts}>
                <View class="border-t border-form-border py-2.5">
                  <Setting id="site-dns-ipv6" regular label="IPv6" checked={!!status()?.ipv6}
                    disabled={busy()} change={() => void apply({ ipv6: !status()!.ipv6 })} />
                </View>
              </If>
            </View>
          </View>
          <Rules status={status()!} reveal={p.reveal} disabled={busy()} />
        </If>
      </View></Scroll>
    </View>
  </Sheet>
}

// Keep required and installed sets distinct, but only display each name once.
// A stale resolver is still visible after the last matching site is removed.
function Rules(p: {status: SiteDnsStatus; reveal: Reveal; disabled: boolean}) {
  const locating = signal("")
  const problem = signal<{domain:string; revision:string; message:string} | undefined>(undefined)
  let current = true
  cleanup(() => { current = false })
  const locate = async (domain: string) => {
    if (p.disabled || locating()) return
    const { revision } = p.status
    locating.set(domain)
    problem.set(undefined)
    try {
      if (!await p.reveal({domain, revision})) throw new Error()
    } catch (error) {
      if (!current || revision !== p.status.revision) return
      const message = error instanceof BackendError && error.code === "siteResolverMissing"
        ? t("sites.dnsMissing", {path:error.message})
        : error instanceof BackendError && error.code === "siteResolverChanged"
          ? text("networkChanged") : text("dnsRevealFailed")
      problem.set({domain, revision, message})
    } finally {
      if (current) locating.set("")
    }
  }
  const groups = computed(() => {
    const { domains, installed, conflicts } = p.status
    const needed = new Set(domains), active = new Set(installed), occupied = new Set(conflicts)
    return [
      { id: "conflicts", label: "dnsConflicts", names: conflicts },
      { id: "installed", label: "dnsInstalled", names: domains.filter(d => active.has(d) && !occupied.has(d)) },
      { id: "unmanaged", label: "dnsUnmanaged", names: domains.filter(d => !active.has(d) && !occupied.has(d)) },
      { id: "unused", label: "dnsUnused", names: installed.filter(d => !needed.has(d) && !occupied.has(d)) },
    ].filter(group => group.names.length)
  })
  return <View class="gap-3">
    <Text role="header" class={formHeading}>{text("dnsDomains")}</Text>
    <View class={formGroup + " px-4"}>
      <If when={!groups().length}><Text class="py-4 text-sm text-muted-foreground">{text("dnsEmpty")}</Text></If>
      <Each of={groups()} key={group => group.label}>{(group,index) =>
        <View class={"gap-2 py-3" + (index() ? " border-t border-form-border" : "")}>
          <View class="flex-row items-center gap-2">
            <View class={"size-2 rounded-full " + (group().id === "conflicts" ? "bg-warning" :
              group().id === "installed" ? "bg-success" : "bg-form-switch-off")} />
            <Text class="shrink text-sm font-medium text-foreground">{text(group().label)}</Text>
            <View class="flex-1" />
            <Text class="text-sm text-muted-foreground tabular-nums">{group().names.length}</Text>
          </View>
          <View testID={"site-dns-" + group().id}>
            <Each of={group().names} key={name => name}>{name => <View>
              <View class="min-h-8 flex-row items-center gap-2">
                <Text class="min-w-0 flex-1 select-text text-sm leading-6 font-mono text-foreground">{name()}</Text>
                <IconButton id={"site-dns-reveal-" + name()} name="FolderOpened" size={16}
                  label={t("sites.dnsReveal", {domain:name()})} loading={locating() === name()}
                  disabled={p.disabled || !!locating()} onPress={() => void locate(name())} />
              </View>
              <If when={problem()?.domain === name() && problem()?.revision === p.status.revision}>
                <Text testID="site-dns-reveal-error" accessibilityLiveRegion="assertive"
                  class="select-text text-sm leading-5 text-destructive">{problem()?.message}</Text>
              </If>
            </View>}</Each>
          </View>
        </View>
      }</Each>
    </View>
    <Text class="text-sm leading-5 text-muted-foreground">{text("dnsScope")}</Text>
  </View>
}
