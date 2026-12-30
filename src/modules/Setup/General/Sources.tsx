import { cleanup, PanResponder, signal, Text, View } from "nsh"
import { Input, Terminal, type TerminalRef } from "nsh/base"
import { request, type BrewSource, type MacPortsConfig, type MacPortsSource, type SourceSelection } from "../../../bridge"
import { HelperButton, HelperTitle } from "../../../components/FlyEnvHelper/Index"
import { messageError, messageSuccess } from "../../../core/Notification"
import { terminalFamily } from "../../../store/Editor"
import { general, half, panel, row, SettingsSelect } from "./Fields"
import { MacPortsController } from "./MacPorts"

const ports = new MacPortsController()
const brew = signal<BrewSource>({ available: false, current: "" })
const switching = signal(false)
const brewSources = ["default", "tsinghua", "bfsu", "tencent", "aliyun", "ustc"]
const previewText = "text-sm leading-[24.5px] text-foreground dark:text-white/70"

function Homebrew() {
  const selected = signal(brew().current)
  const loading = signal(true)
  void request<BrewSource>("settings.brewSource").then(result => {
    brew.set(result)
    selected.set(result.current)
  }).catch(messageError).finally(() => loading.set(false))
  const disabled = () => !brew().available || loading() || switching() || !selected() || selected() === brew().current
  async function change() {
    if (disabled()) return
    switching.set(true)
    try {
      const result = await request<BrewSource>("settings.switchBrewSource", { source: selected() } satisfies SourceSelection)
      brew.set(result)
      selected.set(result.current)
      messageSuccess("general.base.success")
    } catch (error) {
      selected.set(brew().current)
      messageError(error)
    } finally {
      switching.set(false)
    }
  }
  return <View class={half}>
    <HelperTitle heading={general("base.brewSrcSwitch")} />
    <View testID="settings-brew-panel" class={panel + " gap-3"}>
      <SettingsSelect id="settings-brew" title={general("base.brewSrcSwitch")} value={selected()} change={value => selected.set(value)}
        choices={brewSources.map(value => ({ value, title: general(value === "default" ? "common.value.default" : "setup." + value) }))}
        disabled={!brew().available} />
      <HelperButton id="settings-brew-switch" text={general("base.switch")} disabled={disabled()}
        loading={switching()} press={change} />
    </View>
  </View>
}

function PreviewFile(p: { file: MacPortsConfig }) {
  const id = "settings-macports-" + (p.file.path.endsWith("/sources.conf") ? "sources" : "config")
  // The original read-only textarea starts at six rows and resizes down to one.
  const height = signal(6 * 21 + 10)
  let start = 0
  const resize = PanResponder.create({
    onStartShouldSetPanResponder: () => true,
    onPanResponderGrant: () => { start = height() },
    onPanResponderMove: (_, { dy }) => height.set(Math.max(31, start + dy)),
  })
  return <View class="relative mt-2">
    <Text testID={id + "-label"} class={"h-[24.5px] " + previewText}>{p.file.path}</Text>
    <Input testID={id} readonly multiline accessibilityLabel={p.file.path} value={p.file.content}
      class="w-full px-[11px] py-[5px] rounded border border-form-border bg-onboarding-card text-sm leading-[21px] text-dialog-foreground"
      style={{ height: height() }} />
    {/* Keep the grab point clear of General's vertical scrollbar. */}
    <View testID={id + "-resize"} class="absolute bottom-px right-[5px] w-[18px] h-4 cursor-row-resize items-end justify-end pb-1"
      {...resize.panHandlers}>
      <View class="h-1 w-2 -rotate-45 border-b border-t border-muted-foreground" style={{ pointerEvents: "none" }} />
    </View>
  </View>
}

function PortTerminal() {
  let mounted: TerminalRef | undefined
  cleanup(() => ports.detach(mounted))
  return <Terminal testID="macports-terminal" accessibilityLabel={general("nodejs.Terminal")}
    class="flex-1 min-h-0 w-full bg-card text-helper-terminal-ink"
    fontFamily={terminalFamily("Menlo, Monaco, monospace")} fontSize={14} lineHeight={19} scrollback={1000}
    ref={view => { mounted = view; ports.mount(view) }}
    onData={({ data }) => ports.write(data)} onResize={size => ports.resize(size)} />
}

function MacPorts() {
  const status = signal<MacPortsSource>({ available: false, current: "", items: [] })
  const selected = signal("")
  void request<MacPortsSource>("settings.macPortsSource").then(result => {
    status.set(result)
    selected.set(result.current)
  }).catch(messageError)
  return <View class={half}>
    <HelperTitle heading={general("util.macPortsSrcSwitch")} />
    <View testID="settings-macports-panel" class={panel + " gap-3"}>
      <SettingsSelect id="settings-macports" title={general("util.macPortsSrcSwitch")} value={selected()} change={value => selected.set(value)}
        choices={status().items.map(item => ({ value: item.url, title: general(item.key) }))} disabled={!status().available} />
      <HelperButton id="settings-macports-switch" text={general("base.switch")} loading={ports.busy()}
        disabled={!status().available || ports.busy()} press={() => void ports.prepare(selected())} />
    </View>
    <If when={!!ports.preview()}>
      <View class="mt-4">
        <Text testID="settings-macports-note" class={previewText}>{general("util.macPortsSourceTerminal")}</Text>
        <Each of={ports.preview()?.files ?? []} key={file => file.path}>
          {file => <PreviewFile file={file()} />}
        </Each>
        <View class="mt-3 self-start">
          <HelperButton id="settings-macports-apply" text={general("nodejs.openIN") + " " + general("nodejs.Terminal")}
            disabled={ports.busy()} press={() => ports.apply()} />
        </View>
      </View>
    </If>
    <Each of={ports.outcomes()} key={result => result.path}>
      {result => <Text class={"mt-2 " + previewText}>
        {result().path + ": " + general("util.macPortsSourceOutcome." + result().status)}
      </Text>}
    </Each>
    <If when={!!ports.preview() || ports.hasOutput()}>
      <View testID="settings-macports-console" class="mt-3 h-64">
        <If when={ports.hasOutput()}><PortTerminal /></If>
      </View>
    </If>
  </View>
}

export function Sources() {
  return <View class={row}><Homebrew /><MacPorts /></View>
}
