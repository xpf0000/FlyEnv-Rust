import { cleanup, Image, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Combobox, Dialog as Modal, Input } from "nsh/base"
import { BackendError, request, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { button, ChoiceField } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import type { VersionPreferences } from "../../core/Module/VersionPreferences"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations, Rule, Tunnel, Zone } from "./Wire"

export type Dialog = { kind: "add" } | { kind: "edit" | "addRule"; item: Tunnel } |
  { kind: "editRule"; item: Tunnel; rule: Rule }

registerMessages("tunnelForm", {
  edit: ["Edit", "编辑"],
  rule: ["Tunnel Rule", "隧道规则"],
  online: ["Online Domain", "线上域名"],
  local: ["Local Domain", "本地域名"],
  duplicate: ["The same online domain name already exists.", "相同的线上域名已存在"],
  missing: ["Cloudflared not found. Please install it.", "未找到Cloudflared，请先安装"],
  creation: [
    "Tunnel creation failed. Please check if the ApiToken is correct and ensure you have Cloudflare Tunnel edit permissions.",
    "隧道创建失败。请检查ApiToken是否正确，以及是否有Cloudflare Tunnel编辑权限。",
  ],
  select: ["Select", "请选择"],
  ok: ["OK", "确定"],
})
const label = (key: string) => t("tunnelForm." + key)
const tokenLabel = "Cloudflare ApiToken"
const zoneLabel = "Cloudflare Zone ID"
const accountLabel = "Cloudflare Account ID"
const field = "h-8 min-w-0 rounded border bg-dialog px-[10px] text-sm text-dialog-foreground focus:border-primary "
const combo = "h-8 min-w-0 flex-row items-center rounded border bg-dialog px-3 focus-within:border-primary "
const popup = "rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md"
const action = button + " h-8 rounded px-[15px] border "

function Row(p: { name: string; optional?: boolean; error?: string; children: JSX.Element }) {
  return <View class="h-20 shrink-0">
    <View class="h-[22px] mb-2 flex-row items-center gap-1">
      <If when={!p.optional}><Text class="text-sm text-error-label">*</Text></If>
      <Text class="text-sm text-dialog-foreground">{p.name}</Text>
    </View>
    {p.children}
    <If when={!!p.error}><Text accessibilityLiveRegion="polite" class="pt-0.5 text-xs text-error-label">{p.error}</Text></If>
  </View>
}

function Filter(p: {
  id: string; name: string; options: { title: string; value: string }[]
  value: string; invalid?: boolean; change(value: string): void
}) {
  const open = signal(false)
  return <Combobox testID={p.id} inputTestID={p.id + "-input"} accessibilityLabel={p.name}
    class={combo + "gap-2 " + (p.invalid ? "border-error-label" : "border-input hover:border-disabled")}
    inputClass="flex-1 min-w-0 text-sm text-dialog-foreground placeholder:text-disabled"
    items={p.options} value={p.value ? [p.value] : []} placeholder={p.value || label("select")}
    onChange={({ value }) => { if (value[0]) p.change(value[0]) }}
    onOpenChange={e => open.set(e.open)}
    triggerButton={<View class="size-3.5 items-center justify-center" accessibilityLabel={p.name}>
      <View class={"size-2 rotate-45 border-disabled " + (open() ? "mt-1 border-t border-l" : "mb-1 border-b border-r")} />
    </View>}
    offset={12} margin={8} popupClass={popup} listClass="max-h-[260px]"
    itemClass="h-[34px] justify-center px-5 focus:bg-dropdown-focus"
    renderItem={item => <Text testID={p.id + "-option-" + encodeURIComponent(item.value)}
      style={{ numberOfLines: 1, textOverflow: "ellipsis" }}
      class={"text-sm " + (item.value === p.value ? "font-semibold text-primary" : "text-dialog-foreground")}>{item.title}</Text>}
    empty={<Text class="p-3 text-center text-sm text-muted-foreground">{t("empty")}</Text>} />
}

function LocalDomain(p: { value: string; change(value: string): void }) {
  const hosts = signal<string[]>([])
  const open = signal(false)
  let active = true
  cleanup(() => { active = false })
  // The hosts route returns a SiteList. Only names and optional newline-separated aliases are needed here.
  type Names = { items: { name: string; alias?: string }[] }
  void request<Names>("hosts.ext.sites").then(({ items }) => {
    if (active) hosts.set([...new Set(items.flatMap(site =>
      [site.name, ...(site.alias ?? "").split("\n").map(name => name.trim())]).filter(Boolean))])
  }).catch(error => { if (active) fail(error) })
  const matches = () => {
    const query = p.value.trim().toLowerCase()
    // Native Combobox filters titles once more with the untrimmed input.
    return hosts().filter(host => host.toLowerCase().includes(query))
      .map(value => ({ value, title: p.value.trim() === p.value ? value : p.value }))
  }
  const fill = (value: string) => { p.change(value); open.set(false) }
  return <Combobox testID="tunnel-local" inputTestID="tunnel-local-input" accessibilityLabel={label("local")}
    class={combo + "group flex-1 border-input hover:border-disabled"} inputClass="flex-1 min-w-0 text-sm text-dialog-foreground"
    items={matches()} multiple query={p.value} value={p.value ? [p.value] : []}
    open={open() && !!matches().length} onOpenChange={e => open.set(e.open)}
    onQueryChange={({ query }) => { p.change(query); open.set(true) }}
    onChange={({ value }) => fill(value.at(-1) ?? p.value)}
    offset={12} popupClass={popup} listClass="max-h-[280px]" itemClass="h-[34px] justify-center px-5 focus:bg-dropdown-focus"
    renderItem={item => <Text class="text-sm text-dialog-foreground">{item.value}</Text>}
    suffix={<If when={!!p.value}>
      <Button testID="tunnel-clear-local" accessibilityLabel={t("clear")} onPress={() => fill("")}
        class={button + " size-4 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"}>
        <Image src={icon("close")} class="size-3 tint-disabled" />
      </Button>
    </If>} />
}

export function TunnelDialog(p: {
  dialog: Dialog; client: ModuleClient<Installation, Operations>; items: Tunnel[]; close(): void; saved(): void
}) {
  const d = p.dialog
  const adding = d.kind === "add"
  const editing = d.kind === "edit"
  const item = adding ? undefined : d.item
  const original = d.kind === "editRule" ? d.rule : undefined
  const title = () => (adding || editing ? "Cloudflare Tunnel" : label("rule")) + " " +
    (editing || original ? label("edit") : t("add"))
  const saving = signal(false)
  const clients = signal<string[] | null>(null)
  const bin = signal(item?.cloudflaredBin ?? "")
  const token = signal("")
  const zones = signal<Zone[]>([])
  const account = signal(item?.accountId ?? "")
  const zoneId = signal(original?.zoneId ?? "")
  const zoneName = signal(original?.zoneName ?? "")
  const subdomain = signal(original?.subdomain ?? "")
  const local = signal(original?.localService ?? "")
  const protocol = signal(original?.protocol || "http")
  let active = true, generation = 0
  const dispose = () => { active = false; token.set("") }
  cleanup(dispose)
  const close = () => { if (active && !saving()) { dispose(); p.close() } }

  async function scan() {
    const prefs = await request<VersionPreferences>("cloudflaredPreferences.get")
    if (!active) return
    const installed = await new ModuleClient<Installation>("cloudflared").scan(prefs.dirs, false)
    if (!active) return
    clients.set(installed.map(row => row.bin))
    if (adding) bin.set(installed[0]?.bin ?? "")
  }
  if (adding || editing) void scan().catch(error => { if (active) fail(error) })

  function queryZones(apiToken: string) {
    const current = ++generation
    zones.set([])
    if (adding && apiToken.length < 24) return
    void p.client.specific("zones", { id: item?.id ?? "", apiToken }).then(rows => {
      if (active && current === generation) zones.set(rows)
    }).catch(() => { /* Manual Zone ID and Account ID remain available. */ })
  }
  if (!adding && !editing) queryZones("")
  function selectZone(value: string) {
    zoneId.set(value)
    const zone = zones().find(row => row.id === value)
    if (zone) { zoneName.set(zone.name); account.set(zone.accountId) }
  }
  const duplicate = () => !!subdomain() && !!zoneName() && p.items.some(tunnel => tunnel.dns.some(rule =>
    !(tunnel.id === item?.id && rule.id === original?.id) &&
    rule.subdomain + "." + rule.zoneName === subdomain() + "." + zoneName()))
  const changed = () => !original || zoneId() !== original.zoneId || zoneName() !== original.zoneName ||
    subdomain() !== original.subdomain || local() !== original.localService || protocol() !== (original.protocol || "http")
  function enabled() {
    if (saving() || ((adding || editing) && !clients()?.includes(bin()))) return false
    return editing || ((!adding || !!token()) && !!account() && !!zoneId() && !!zoneName() &&
      !!subdomain() && !!local() && !duplicate() && changed())
  }
  async function submit() {
    if (!active || !enabled()) return
    saving.set(true)
    const rule: Rule = { id: original?.id ?? "", zoneId: zoneId(), zoneName: zoneName(),
      subdomain: subdomain(), localService: local(), protocol: protocol() }
    try {
      const saved = d.kind === "add"
        ? await p.client.specific("add", { apiToken: token(), accountId: account(), cloudflaredBin: bin(), rule })
        : d.kind === "edit"
          ? await p.client.specific("edit", { id: d.item.id, revision: d.item.revision, cloudflaredBin: bin() })
          : await p.client.specific("changeRule", { id: d.item.id, revision: d.item.revision, rule })
      if (!saved) throw new Error(t("operationFailed"))
    } catch (error) {
      if (active) {
        saving.set(false)
        if (error instanceof BackendError && error.code === "savedRestart") { fail(error); dispose(); p.saved(); return }
        // Never forward a raw failure from a token-bearing request to notification history.
        if (adding) notify("tunnelForm.creation", undefined, true)
        else fail(error)
      }
      return
    }
    if (active) { dispose(); p.saved() }
  }
  const clientField = () => <Row name="Cloudflared" error={clients()?.length === 0 ? label("missing") : ""}>
    <Filter id="tunnel-client" name="Cloudflared" value={bin()} invalid={clients()?.length === 0}
      options={(clients() ?? []).map(value => ({ title: value, value }))} change={value => bin.set(value)} />
  </Row>
  const height = () => adding ? windowSize().height * 0.75 :
    Math.min(windowSize().height * 0.85 - 8, editing ? 288.5 : 610)
  return <Modal testID="tunnel-dialog" accessibilityLabel={title()}
    class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg" backdropClass="bg-black/50"
    style={{ width: 600, height: height(), marginTop: windowSize().height * 0.15 }}
    closeOnBackdropPress={!adding && !saving()} closeOnEscape={!adding && !saving()}
    onOpenChange={({ open }) => { if (!open) close() }}>
    <View class="h-[40.5px] flex-row justify-between">
      <Text class="text-lg text-foreground">{title()}</Text>
      <Button testID="tunnel-close" accessibilityLabel={t("close")} class={button + " -mr-1 -mt-2 size-7"}
        disabled={saving()} onPress={close}><Image src={icon("close")} class="size-3 tint-disabled" /></Button>
    </View>
    <Scroll testID="tunnel-body" class="min-h-0 flex-1">
      <View class="px-2 pt-2">
        <If when={adding}>{clientField()}</If>
        <Row name={tokenLabel}>
          <Input testID="tunnel-token" accessibilityLabel={tokenLabel} disabled={!adding || saving()} masked
            class={field + "border-input disabled:bg-dropdown-focus disabled:text-disabled"}
            value={adding ? token() : "••••••••"} onChange={({ value }) => {
              if (adding && !saving()) { token.set(value); queryZones(value) }
            }} />
        </Row>
        <If when={editing} else={
          <View>
            <Row name="Zones" optional>
              <Filter id="tunnel-zones" name="Zones" value={zoneId()} change={selectZone}
                options={zones().map(zone => ({ title: zone.name, value: zone.id }))} />
            </Row>
            <Row name={zoneLabel}>
              <Input testID="tunnel-zone-id" accessibilityLabel={zoneLabel} class={field + "border-input"}
                value={zoneId()} onChange={({ value }) => selectZone(value)} />
            </Row>
            <Row name={accountLabel}>
              <Input testID="tunnel-account" accessibilityLabel={accountLabel} class={field + "border-input"}
                value={account()} onChange={({ value }) => account.set(value)} />
            </Row>
            <Row name={label("online")} error={duplicate() ? label("duplicate") : ""}>
              <View class="w-full h-8 flex-row items-center overflow-hidden">
                <Input testID="tunnel-subdomain" accessibilityLabel={label("online")} value={subdomain()}
                  class={field + "w-[133px] " + (duplicate() ? "border-error-label" : "border-input")}
                  onChange={({ value }) => subdomain.set(value)} />
                <Text class="w-5 text-center text-sm text-dialog-foreground">.</Text>
                <Input testID="tunnel-domain" accessibilityLabel={label("online") + " (Zone)"} value={zoneName()}
                  class={field + "flex-1 " + (duplicate() ? "border-error-label" : "border-input")}
                  onChange={({ value }) => zoneName.set(value)} />
              </View>
            </Row>
            <Row name={label("local")}>
              <View class="w-full h-8 flex-row items-center gap-2">
                <If when={!adding}>
                  <View class="w-[110px] shrink-0">
                    <ChoiceField id="tunnel-protocol" dropdown fill label="HTTP / HTTPS" value={protocol()}
                      items={[{ title: "HTTP", value: "http" }, { title: "HTTPS", value: "https" }]}
                      onChange={value => protocol.set(value)} />
                  </View>
                </If>
                <LocalDomain value={local()} change={value => local.set(value)} />
              </View>
            </Row>
          </View>
        }>{clientField()}</If>
      </View>
    </Scroll>
    <View class="pt-4 flex-row items-center justify-end gap-3">
      <Button testID="tunnel-cancel" class={action + "border-input bg-dialog"} disabled={saving()} onPress={close}>
        <Text class="text-sm text-dialog-foreground">{t("cancel")}</Text>
      </Button>
      <Button testID="tunnel-confirm" class={action + "flex-row gap-1.5 border-primary bg-primary hover:bg-primary-hover"}
        disabled={!enabled()} busy={saving()} onPress={() => void submit()}>
        <If when={saving()}>
          <Image src={icon("icon_refresh")} class={"size-3.5 tint-primary-foreground" + (reduceMotion() ? "" : " animate-spin")} />
        </If>
        <Text class="text-sm text-primary-foreground">{label("ok")}</Text>
      </Button>
    </View>
  </Modal>
}
