import { cleanup, Scroll, signal, Text, View, windowSize } from "nsh"
import { Sheet } from "nsh/base"
import { Action, confirm, font, IconButton, Toggle } from "../../components/UI"
import { SiteRefresh } from "../../components/SiteTable"
import { t } from "../../lang"
import { siteText as text } from "./lang"
import type { SiteDnsRequest, SiteDnsStatus } from "./Wire"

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

export function SiteDns(p: { actions: SiteDnsActions; close(): void }) {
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
  function List(q: { title: string; rows: string[]; warning?: boolean }) {
    return <View class="gap-1">
      <Text class={q.warning ? "text-sm text-destructive" : "text-sm font-semibold text-foreground"}>{q.title}</Text>
      <Text class="select-text text-sm text-muted-foreground">{q.rows.join(", ") || text("dnsEmpty")}</Text>
    </View>
  }
  void load()
  return <Sheet open side="right" accessibilityLabel={text("dns")}
    backdropClass="bg-overlay" popupClass="bg-form-surface" popupStyle={{ width: Math.min(480, windowSize().width - 20) }}
    onOpenChange={event => { if (!event.open) close() }}>
    <View class="min-h-0 flex-1">
      <View class="h-[55px] shrink-0 flex-row items-center gap-3 bg-form-nav pl-3 pr-5">
        <IconButton name="close" id="site-dns-close" label={t("close")} disabled={saving()} onPress={close} />
        <Text class="flex-1 text-base font-semibold text-foreground">{text("dns")}</Text>
        <SiteRefresh id="site-dns-refresh" loading={loading()} disabled={busy()} refresh={() => void load()} />
      </View>
      <Scroll class="min-h-0 flex-1"><View class="gap-4 p-4">
        <Text class="text-sm text-muted-foreground">{text("dnsScope")}</Text>
        <View class="gap-2">
          <If when={!!status()}>
            <Text testID="site-helper-state" class={font}>{text(status()?.available ? "helperReady" : "helperUnavailable")}</Text>
            <If when={status()?.helper === "outdated" || status()?.helper === "otherRoot"}>
              <Text class="text-sm text-muted-foreground">{text(status()?.helper === "outdated" ? "helperOutdated" : "helperOtherRoot")}</Text>
            </If>
          </If>
          <If when={!status()?.available}><View class="flex-row">
            <Action id="site-helper-install" label={text("helperInstall")} disabled={busy()}
              onPress={() => void execute(p.actions.install, text("helperConfirm"))} />
          </View></If>
        </View>
        <If when={!!status()}>
          <View class="flex-row items-center gap-3">
            <Text class={font}>{text("writeHosts")}</Text>
            <Toggle id="site-write-hosts" label={text("writeHosts")} checked={!!status()?.writeHosts}
              disabled={busy()} onChange={() => void apply({ writeHosts: !status()!.writeHosts })} />
          </View>
          <View class="flex-row flex-wrap items-center gap-3">
            <Text class={font}>{text("dnsEnable")}</Text>
            <Toggle id="site-dns-enable" label={text("dnsEnable")} checked={!!status()?.enabled}
              disabled={busy()} onChange={() => void apply({ enabled: !status()!.enabled })} />
            <If when={!!status()?.enabled || !!status()?.writeHosts}>
              <Text class={font}>IPv6</Text>
              <Toggle id="site-dns-ipv6" label="IPv6" checked={!!status()?.ipv6}
                disabled={busy()} onChange={() => void apply({ ipv6: !status()!.ipv6 })} />
            </If>
          </View>
          <Text testID="site-dns-state" class={font} accessibilityLiveRegion="polite">
            {text(status()?.running ? "dnsRunning" : "dnsStopped")} · 127.0.0.1:{status()?.port}
          </Text>
          <List title={text("dnsDomains")} rows={status()?.domains ?? []} />
          <List title={text("dnsInstalled")} rows={status()?.installed ?? []} />
          <If when={!!status()?.conflicts.length}>
            <List title={text("dnsConflicts")} rows={status()?.conflicts ?? []} warning />
          </If>
          <If when={!!status()?.error}>
            <Text class="select-text text-sm text-destructive">{status()?.error}</Text>
          </If>
          <If when={!!status() && (status()?.enabled || status()?.writeHosts || status()?.running || !!status()?.installed.length) && dnsPending(status()!)}>
            <View class="flex-row"><Action id="site-dns-sync" label={text(status()?.enabled ? "dnsSync" : status()?.running || status()?.installed.length ? "dnsRemove" : "syncHosts")}
              disabled={busy()} onPress={() => void apply({})} /></View>
          </If>
        </If>
        <If when={!!error() && error() !== status()?.error}>
          <Text testID="site-dns-error" accessibilityLiveRegion="assertive" class="select-text text-sm text-destructive">{error()}</Text>
        </If>
      </View></Scroll>
    </View>
  </Sheet>
}
