import { cleanup, colorScheme, computed, effect, Image, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Select, Terminal } from "nsh/base"
import type { Installation } from "../../bridge"
import { Action, button, panel } from "../../components/UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { terminalFamily } from "../../store/Editor"
import emptyLight from "../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../assets/icons/mkcert-empty-dark.svg"
import refresh from "../../../assets/icons/icon_refresh.svg"
import type { MkCertTask } from "./Task"
import type { Location, Site } from "./Wire"

const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const

function SmallButton(p: {
  id: string; label: string; primary?: boolean; disabled?: boolean; loading?: boolean; onPress(): void
}) {
  return <Button testID={p.id} accessibilityLabel={p.label} disabled={p.disabled} onPress={p.onPress}
    class={button + " h-6 shrink-0 flex-row gap-1 rounded border px-[11px] " +
      (p.primary ? "border-primary bg-primary hover:bg-primary-hover" : "border-border bg-card")}>
    <If when={p.loading}><Image src={refresh} class="size-3 animate-spin tint-primary-foreground" /></If>
    <Text class={p.primary ? "text-xs font-medium text-primary-foreground" : "text-xs font-medium text-foreground"}>
      {p.label}
    </Text>
  </Button>
}

function VersionSelect(p: { versions: Installation[]; task: MkCertTask; bin: string }) {
  const expanded = signal(false)
  return <Select testID="mkcert-bin" accessibilityLabel="mkcert" value={p.bin}
    items={p.versions.map(item => ({ title: item.bin, value: item.bin }))}
    disabled={p.task.active()} cover={false} offset={12}
    popupClass="rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md"
    popupStyle={{ width: Math.min(windowSize().width - 32, p.versions.reduce((width, item) =>
      Math.max(width, 44 + item.bin.length * 7.5), 208)) }}
    itemClass="h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
    renderItem={item => <Text style={clip}>{item.title}</Text>}
    onOpenChange={({ open }) => expanded.set(open)}
    onChange={({ value }) => {
      if (!p.task.active() && value && p.versions.some(item => item.bin === value)) p.task.selection.set(value)
    }}
    trigger={<View class="h-6 w-52 flex-row items-center gap-2 rounded border border-form-border bg-card px-2 hover:border-primary">
      <Text class={"flex-1 text-xs " + (p.bin ? "text-foreground" : "text-muted-foreground")} style={clip}>
        {p.bin || t("mkcert.select")}
      </Text>
      <View class={"size-[7px] rotate-45 border-disabled " + (expanded() ? "mt-1 border-t border-l" : "mb-1 border-b border-r")} />
    </View>} />
}

function TerminalCard(p: { task: MkCertTask }) {
  let unbind: (() => void) | undefined
  cleanup(() => unbind?.())
  const finished = () => p.task.phase() === "finished" || p.task.phase() === "confirming"
  return <>
    <View class="w-full flex-1 min-h-0 overflow-hidden p-5">
      <If when={!!p.task.error()}><Text class="text-sm text-destructive">{p.task.error()}</Text></If>
      <Terminal testID="mkcert-terminal" class="w-full flex-1 min-h-0 bg-card"
        accessibilityLabel={t("terminal")} cursorClass="bg-foreground/60" scrollback={3000}
        fontFamily={terminalFamily()} fontSize={14} lineHeight={17}
        ref={view => { unbind?.(); unbind = p.task.bind(view) }}
        onData={({ data }) => p.task.write(data)}
        onResize={({ cols, rows }) => p.task.resize(cols, rows)} />
    </View>
    <View class="h-[69px] shrink-0 flex-row items-center gap-3 px-5 border-t border-border">
      <If when={finished()} else={
        <Button testID="mkcert-cancel" accessibilityLabel={t("cancel")} disabled={!p.task.canCancel()}
          class={button + " h-8 border border-border bg-card px-[15px]"} onPress={() => p.task.cancel()}>
          <Text class="text-sm text-foreground">{t("cancel")}</Text>
        </Button>
      }>
        <Button testID="mkcert-confirm" accessibilityLabel={t("mkcert.confirm")} disabled={p.task.phase() !== "finished"}
          class={button + " h-8 border border-primary bg-primary hover:bg-primary-hover px-[15px]"}
          onPress={() => void p.task.confirm()}>
          <Text class="text-sm text-primary-foreground">{t("mkcert.confirm")}</Text>
        </Button>
      </If>
      <If when={p.task.canRetry()}>
        <Action id="mkcert-retry" label={t("retry")} onPress={() => p.task.retry()} />
      </If>
    </View>
  </>
}

function SiteCard(p: { task: MkCertTask; site: Site; bin: string; reveal(kind: Location, id: string): void }) {
  const result = () => p.task.results().find(item => item.id === p.site.id)
  return <View class="mb-6 rounded-lg border border-gray-200 dark:border-gray-600 p-4">
    <View class="h-6 flex-row items-center justify-between mb-3">
      <Text class="flex-1 text-base font-semibold text-foreground" style={clip}>{p.site.name}</Text>
      <View class="flex-row items-center gap-2">
        <If when={!!result()}>
          <Text class={result()?.error ? "text-xs text-red-500" : "text-xs text-emerald-500"}>
            {t(result()?.ok ? "mkcert.batchOk" : "mkcert.batchFail")}
          </Text>
        </If>
        <SmallButton id={"mkcert-generate-" + p.site.id} label={t("mkcert.generate")} primary
          disabled={p.task.active()} onPress={() => p.task.start(p.bin, "generate", [p.site])} />
      </View>
    </View>
    <View class="gap-1 mb-3">
      <Each of={["cert", "key"] as const} key={kind => kind}>{kind =>
        <View class="h-4 flex-row items-center">
          <Text class="w-10 text-xs text-gray-500 font-bold">{kind() + ":"}</Text>
          <Button testID={"mkcert-" + kind() + "-" + p.site.id} class="min-w-0 shrink"
            accessibilityLabel={p.site[kind()]} onPress={() => p.reveal(kind(), p.site.id)}>
            <Text class="text-xs text-gray-500 font-mono hover:text-yellow-500" style={clip}>{p.site[kind()]}</Text>
          </Button>
        </View>
      }</Each>
    </View>
    <If when={!!result()?.error}><Text class="text-xs text-red-500 leading-4">{result()?.error}</Text></If>
  </View>
}

function Summary(p: { task: MkCertTask }) {
  const ok = () => p.task.results().filter(row => row.ok && !row.error).length
  const failures = () => p.task.results().length - ok()
  return <If when={p.task.results().length > 0}>
    <Text testID="mkcert-summary" class={"mx-4 mt-4 h-5 text-sm " + (failures() ? "text-amber-500" : "text-emerald-500")}>
      {t("mkcert.batchSummary", { ok: ok(), fail: failures() })}
    </Text>
  </If>
}

export function Certs(p: { task: MkCertTask; versions: Installation[] }) {
  const client = p.task.client
  const root = signal("")
  const sites = signal<Site[]>([])
  const loaded = signal(false)
  const version = () => p.versions.find(item => item.bin === p.task.selection()) ??
    p.versions.find(item => item.inEnvironment) ?? p.versions.find(item => item.inPath) ?? p.versions[0]
  const active = computed(() => p.task.active())
  const bin = () => active() ? p.task.selection() : version()?.bin ?? ""
  const reveal = (kind: Location, id = "") => {
    void client.specific("reveal", { kind, id, bin: bin() }).catch(fail)
  }
  effect(() => {
    const selected = bin()
    root.set("")
    if (!selected) return
    let live = true
    cleanup(() => { live = false })
    void client.specific("caRoot", { bin: selected }).then(path => {
      if (live) root.set(path)
    }).catch(error => { if (live) fail(error) })
  })
  effect(() => {
    if (active() || !p.versions.length) return
    let live = true
    cleanup(() => { live = false })
    sites.set([])
    loaded.set(false)
    void client.specific("sites", {}).then(rows => {
      if (!live) return
      sites.set(rows)
      loaded.set(true)
    }).catch(error => { if (live) fail(error) })
  })
  return <View class={panel} testID="mkcert-certs">
    <View class="h-[59px] justify-center px-3 border-b border-border">
      <View class="w-full h-[30px] flex-row items-center justify-between overflow-hidden gap-4">
        <View class="shrink-0 flex-row items-center gap-2">
          <Text class="text-sm text-foreground">mkcert</Text>
          <VersionSelect versions={p.versions} task={p.task} bin={bin()} />
        </View>
        <View class="flex-1 min-w-0 flex-row items-center gap-2 justify-end overflow-hidden">
          <Text class="shrink-0 font-bold text-sm text-foreground">{t("mkcert.carootLabel") + ":"}</Text>
          <If when={!!root()}>
            <Button class="min-w-0 shrink" testID="mkcert-caroot" accessibilityLabel={root()} onPress={() => reveal("caroot")}>
              <Text class="text-sm text-foreground hover:text-yellow-500" style={clip}>{root()}</Text>
            </Button>
          </If>
          <SmallButton id="mkcert-install" primary label={t("mkcert.installCA")} loading={p.task.active()}
            disabled={!bin() || p.task.active()} onPress={() => p.task.start(bin(), "install", [])} />
          <View class="ml-3 shrink-0">
            <SmallButton id="mkcert-generate-all" label={t("mkcert.generateAll")}
              disabled={!bin() || p.task.active() || !sites().length}
              onPress={() => p.task.start(bin(), "generate", sites())} />
          </View>
        </View>
      </View>
    </View>
    <If when={p.task.active()} else={
      <If when={!!bin() && loaded()}>
        <Scroll class="flex-1 min-h-0">
          <View class="p-5">
            <If when={sites().length > 0} else={
              <View class="items-center py-10 gap-5">
                <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
                <Text class="text-sm text-muted-foreground">{t("mkcert.noSSLHosts")}</Text>
              </View>
            }>
              <Summary task={p.task} />
              <Each of={sites()} key={site => site.id}>{site =>
                <SiteCard task={p.task} site={site()} bin={bin()} reveal={reveal} />
              }</Each>
            </If>
          </View>
        </Scroll>
      </If>
    }>
      <TerminalCard task={p.task} />
    </If>
  </View>
}
