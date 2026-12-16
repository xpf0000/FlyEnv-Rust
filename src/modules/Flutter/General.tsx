import { Clipboard, Scroll, signal, Text, untracked, View, type JSX, type ScrollRef } from "nsh"
import { Button, Tab, Tabs, Tooltip } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { button, faint } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import { generalState, type GeneralState } from "./GeneralState"
import type { AdvancedAction, DoctorStatus, Operations } from "./Wire"
import "./GeneralMessages"

const tr = (key: string) => t("flutterGeneral." + key)
const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const
const card = "shrink-0 rounded border border-border bg-card overflow-hidden"
const heading = "h-[52px] shrink-0 flex-row items-center justify-between px-3 border-b border-border"
const title = "text-[13px] font-medium text-foreground"
const row = "flex-row items-center gap-1.5 min-h-8 py-[5px] border-b border-border"
const tone = {
  ok: { mark: "✓", icon: "bg-success/20", text: "text-success", edge: "border-success/50", bar: "bg-success" },
  error: { mark: "✗", icon: "bg-destructive/20", text: "text-destructive", edge: "border-destructive/50", bar: "bg-destructive" },
  warning: { mark: "!", icon: "bg-warning/20", text: "text-warning", edge: "border-warning/50", bar: "bg-warning" },
  unknown: { mark: "?", icon: "bg-muted", text: "text-muted-foreground", edge: "border-border", bar: "bg-muted" },
}
const status = (ok: boolean | null) => ok === null ? tone.warning : ok ? tone.ok : tone.error

async function copy(value: string) {
  if (!value) return
  try {
    const failed = await Clipboard.writeText(value) === "failed"
    notify(failed ? "clipboardError" : "flutterGeneral.copiedToClipboard", undefined, failed)
  } catch (error) { fail(error) }
}

function Link(p: { id: string; label: string; disabled?: boolean; press(): void }) {
  return <Button testID={"flutter-" + p.id} accessibilityLabel={p.label} disabled={p.disabled}
    class={button + " h-5 px-1 shrink-0"} onPress={p.press}>
    <Text class="text-xs text-foreground hover:text-primary">{p.label}</Text>
  </Button>
}

function StatusBar(p: { state: GeneralState }) {
  return <View class="flex-row gap-2 shrink-0">
    <Each of={p.state.status()} key={item => item.key}>{item =>
      <View testID={"flutter-" + item().key} accessibilityLabel={item().value}
        class={"relative flex-1 min-w-0 flex-row items-center gap-2.5 overflow-hidden rounded-[10px] border bg-card h-[65px] py-[11px] pl-3 pr-[14px] " + status(item().ok).edge}>
        <View class={"size-[34px] rounded-full items-center justify-center shrink-0 " + status(item().ok).icon}>
          <Text class={"text-sm font-bold " + status(item().ok).text}>{status(item().ok).mark}</Text>
        </View>
        <View class="flex-1 min-w-0 gap-[3px]">
          <Text class="text-[10px] leading-[18px] text-foreground opacity-50 tracking-[0.7px]" style={clip}>{item().label.toUpperCase()}</Text>
          <Text class="text-xs leading-5 font-semibold text-foreground" style={clip}>{item().value}</Text>
        </View>
        <View class={"absolute bottom-0 left-0 right-0 h-[3px] " + status(item().ok).bar} />
      </View>
    }</Each>
  </View>
}

function Tip(p: { text: string }) {
  return <Tooltip delay={600} class="rounded border border-border bg-popover px-2 py-1">
    <Text class="text-xs text-popover-foreground">{p.text}</Text>
  </Tooltip>
}

function Info(p: { label: string; value?: string; bold?: boolean; mono?: boolean; env?: boolean; last?: boolean }) {
  return <View class={p.last ? "flex-row items-center gap-1.5 min-h-8 py-[5px]" : row}>
    <Text class={p.env ? "w-[120px] text-[10px] text-muted-foreground" : "w-[74px] text-[11px] text-muted-foreground"}>{p.label}</Text>
    <View class="flex-1 min-w-0" tooltip={p.value ? <Tip text={p.value} /> : undefined}>
      <Text class={"text-foreground " + (p.mono ? "font-mono text-[11px]" : p.bold ? "font-semibold text-xs" : "text-xs")}
        style={clip}>{p.value || "—"}</Text>
    </View>
  </View>
}

function Tag(p: { status: DoctorStatus; value: string }) {
  return <View class={"self-start px-[5px] h-5 justify-center rounded border " + tone[p.status].edge + " " + tone[p.status].icon}>
    <Text class={"text-xs " + tone[p.status].text}>{p.value}</Text>
  </View>
}

function InfoCard(p: { label: string; id: string; loading: boolean; refresh(): void; children: JSX.Element }) {
  return <View class={card}>
    <View class={heading}>
      <Text class={title}>{p.label}</Text>
      <Link id={p.id + "-refresh"} label={t("refresh")} disabled={p.loading} press={p.refresh} />
    </View>
    <View class="p-5">
      <If when={p.loading} else={p.children}>
        <View class="gap-4 animate-pulse">
          <Each of={[0, 1, 2, 3, 4]} key={n => n}>{n =>
            <View class={n() === 4 ? "w-2/3 h-4 rounded bg-muted" : "h-4 rounded bg-muted"} />
          }</Each>
        </View>
      </If>
    </View>
  </View>
}

function Details(p: { state: GeneralState }) {
  const s = p.state
  const sdk = s.sdk
  const channel = () => sdk()?.channel
  const source = () => {
    switch (sdk()?.source) {
      case "path": return tr("sourcePath")
      case "custom": return tr("sourceCustom")
      case "default": return tr("sourceDefault")
      case "flyenv": return tr("sourceFlyenv")
      default: return sdk()?.source ? tr("sourceUnknown") : "—"
    }
  }
  const dirs = () => sdk()?.searchDirs ?? []
  return <InfoCard label={tr("sdkDetails")} id="sdk" loading={s.sdkLoading()} refresh={() => void s.loadSdk()}>
    <If when={!!sdk()?.flutterVersion || !!sdk()?.flutterBin} else={
      <Text class={faint + " py-1.5"}>{tr("sdkNotFound")}</Text>
    }>
      <Info label="Flutter" value={sdk()?.flutterVersion} bold />
      <Info label="Dart" value={sdk()?.dartVersion} bold />
      <View class={row}>
        <Text class="w-[74px] text-[11px] text-muted-foreground">Channel</Text>
        <Tag status={channel() === "stable" ? "ok" : channel() === "beta" ? "warning" :
          channel() === "master" || channel() === "main" ? "error" : "unknown"} value={channel() || "—"} />
      </View>
      <Info label={t("source")} value={source()} />
      <View class={row}>
        <Text class="w-[74px] text-[11px] text-muted-foreground">{tr("searchDirs")}</Text>
        <View class="flex-1 min-w-0 flex-row items-center justify-between">
          <Text style={clip} class="text-xs text-foreground shrink min-w-0">{t("flutterGeneral.scanned", { count: dirs().length })}</Text>
          <If when={dirs().length > 0}>
            <Link id="search-toggle" label={tr(s.showDirs() ? "hide" : "show")} press={() => s.showDirs.set(!s.showDirs())} />
            <Link id="search-copy" label={tr("copyPaths")} press={() => void copy(dirs().join("\n"))} />
          </If>
        </View>
      </View>
      <If when={s.showDirs() && dirs().length > 0}>
        <Scroll testID="flutter-search-list" class="max-h-[120px] border rounded-md border-border bg-muted p-1.5 mb-1.5">
          <Each of={dirs()} key={dir => dir}>{dir =>
            <View tooltip={<Tip text={dir()} />}>
              <Text class="font-mono text-[10px] leading-[15px] px-1 py-0.5 text-foreground" style={clip}>{dir()}</Text>
            </View>
          }</Each>
        </Scroll>
      </If>
      <Info label="Engine" value={sdk()?.engineRevision.slice(0, 10)} mono />
      <Info label="Build Date" value={sdk()?.buildDate} />
      <Info label="Binary" value={sdk()?.flutterBin || tr("notFound")} mono last />
    </If>
  </InfoCard>
}

function Left(p: { state: GeneralState }) {
  const s = p.state
  const badges = [{ status: "ok", label: "OK" }, { status: "warning", label: "Warn" }, { status: "error", label: "Error" }] as const
  return <Scroll testID="flutter-left" class="w-[272px] shrink-0 h-full">
    <View class="gap-2.5">
      <Details state={s} />
      <View class={card}>
        <View class={heading}><Text class={title}>{tr("environment")}</Text></View>
        <View class="p-5">
          <Info label="ANDROID_HOME" value={s.android()?.env.ANDROID_HOME} mono env />
          <Info label="ANDROID_SDK_ROOT" value={s.android()?.env.ANDROID_SDK_ROOT} mono env />
          <Info label="JAVA_HOME" value={s.android()?.env.JAVA_HOME} mono env />
          <Info label="FLUTTER_ROOT" mono env last />
        </View>
      </View>
      <InfoCard label={tr("doctorSnapshot")} id="doctor" loading={s.doctorLoading()} refresh={() => void s.loadDoctor()}>
        <If when={s.doctor().length > 0} else={<Text class={faint + " py-1.5"}>{tr("doctorClickRefresh")}</Text>}>
          <View class="flex-row gap-1.5 mb-2 flex-wrap">
            <Each of={badges} key={badge => badge.status}>{badge =>
              <Tag status={badge().status} value={s.doctor().filter(item => item.status === badge().status).length + " " + badge().label} />
            }</Each>
          </View>
          <Each of={s.doctor()}>{item =>
            <View class="flex-row items-center gap-[7px] py-1 border-b border-border" tooltip={<Tip text={item().title} />}>
              <View class={"size-[18px] shrink-0 items-center justify-center rounded-full " + tone[item().status].icon}>
                <Text class={"text-[10px] font-bold " + tone[item().status].text}>{tone[item().status].mark}</Text>
              </View>
              <Text class="flex-1 text-xs text-foreground" style={clip}>{item().title}</Text>
            </View>
          }</Each>
        </If>
      </InfoCard>
    </View>
  </Scroll>
}

interface Command {
  label: string
  action: AdvancedAction
  arg?: string
  primary?: boolean
}
const commands: { id: string; title: string; description: string; project?: boolean; actions: Command[] }[] = [
  { id: "sdk", title: "Flutter SDK", description: "Upgrade Flutter and manage channels.", actions: [
    { label: "flutter upgrade", action: "upgrade", primary: true }, { label: "List channels", action: "channel-list" },
  ] },
  { id: "pub", title: "Pub Tools", description: "Manage dependencies for your Flutter project.", project: true, actions: [
    { label: "pub get", action: "pub-get", primary: true }, { label: "pub upgrade", action: "pub-upgrade" },
    { label: "pub outdated", action: "pub-outdated" }, { label: "pub deps", action: "pub-deps" },
  ] },
  { id: "build", title: "Build", description: "Build Flutter app for different targets.", project: true, actions: [
    { label: "APK debug", action: "build-apk" }, { label: "APK release", action: "build-apk-release", primary: true },
    { label: "Web", action: "build-web" }, { label: "Windows", action: "build-windows" }, { label: "Clean", action: "clean" },
  ] },
  { id: "quality", title: "Quality", description: "Code analysis, formatting, and testing.", project: true, actions: [
    { label: "flutter analyze", action: "analyze" }, { label: "flutter test", action: "test" }, { label: "dart format", action: "format" },
  ] },
  { id: "doctor-cmd", title: "Doctor", description: "Run full verbose Flutter doctor diagnostic.", actions: [
    { label: "flutter doctor -v", action: "doctor", primary: true },
  ] },
]
const channels: Command[] = ["stable", "beta", "master"].map(arg => ({ label: arg, action: "channel-switch", arg }))

function CommandButtons(p: { state: GeneralState; actions: Command[]; project?: boolean }) {
  const s = p.state
  return <View class="flex-row flex-wrap gap-y-1.5 gap-x-[18px]">
    <Each of={p.actions} key={cmd => cmd.label}>{cmd =>
      <Button testID={"flutter-run-" + cmd().action + (cmd().arg ? "-" + cmd().arg : "")}
        accessibilityLabel={cmd().label} disabled={!!s.active() || (!!p.project && !s.dir())}
        onPress={() => void s.run(cmd().action, p.project ? s.dir() : cmd().arg ?? "")}
        class={button + " h-6 rounded border px-[11px] " +
          (cmd().primary ? "border-primary bg-primary hover:bg-primary-hover" : "border-form-border bg-card")}>
        <Text class={cmd().primary ? "text-xs font-medium text-primary-foreground" : "text-xs font-medium text-foreground"}>{cmd().label}</Text>
      </Button>
    }</Each>
  </View>
}

function CommandCenter(p: { state: GeneralState }) {
  const s = p.state
  const choosing = signal(false)
  const pane = () => commands.find(cmd => cmd.id === s.tab()) ?? commands[0]
  const browse = async () => {
    if (choosing()) return
    choosing.set(true)
    try {
      const value = await FlyEnv.chooseProjectDirectory()
      if (s.live() && value) s.dir.set(value)
    } catch (error) {
      if (s.live()) fail(error)
    } finally { choosing.set(false) }
  }
  return <View class={card}>
    <View class={heading}>
      <Text class={title}>{tr("commandCenter")}</Text>
      <View class={"px-2.5 py-0.5 rounded-full " + (s.active() ? "bg-primary/20 animate-pulse" : "bg-muted")}>
        <Text class={s.active() ? "text-[11px] text-primary" : "text-[11px] text-muted-foreground"}>{s.active() || tr("idle")}</Text>
      </View>
    </View>
    <View class="p-5">
      <Tabs testID="flutter-commands" class="h-10 flex-row justify-between max-w-[428px] border-b border-border">
        <Each of={commands} key={cmd => cmd.id}>{cmd =>
          <Tab testID={"flutter-cmd-" + cmd().id} accessibilityLabel={cmd().title} selected={s.tab() === cmd().id}
            onPress={() => s.tab.set(cmd().id)} class={s.tab() === cmd().id ?
              "h-10 justify-center border-b-2 border-primary" : "h-10 justify-center"}>
            <Text class={s.tab() === cmd().id ? "text-sm font-medium text-primary" : "text-sm font-medium text-foreground hover:text-primary"}>{cmd().title}</Text>
          </Tab>
        }</Each>
      </Tabs>
      <View class="pt-3 pb-1">
        <Text class={faint + " leading-5 mb-2.5"}>{pane().description}</Text>
        <If when={pane().project}>
          <View class="flex-row items-center overflow-hidden h-6 border border-form-border rounded max-w-[480px] mb-2">
            <Text class={"flex-1 text-xs px-2 " + (s.dir() ? "text-foreground" : "text-muted-foreground")} style={clip}>
              {s.dir() || "Flutter project directory"}
            </Text>
            <Button testID="flutter-browse" accessibilityLabel="Browse" disabled={choosing()} onPress={() => void browse()}
              class={button + " h-6 px-5 bg-muted border-l border-form-border"}>
              <Text class={faint}>Browse</Text>
            </Button>
          </View>
        </If>
        <CommandButtons state={s} actions={pane().actions} project={pane().project} />
        <If when={s.tab() === "sdk"}>
          <Text class="text-[11px] leading-[19px] text-muted-foreground mt-2.5 mb-1.5">Switch channel:</Text>
          <CommandButtons state={s} actions={channels} />
        </If>
      </View>
    </View>
  </View>
}

function Console(p: { state: GeneralState }) {
  const s = p.state
  let scroll: ScrollRef | undefined
  return <View class="mt-2.5 flex-1 min-h-0 overflow-hidden rounded-lg border border-border">
    <View class="flex-row items-center justify-between px-3 py-[7px] border-b border-border bg-background shrink-0">
      <View class="flex-row items-center gap-2">
        <View class={s.active() ? "size-2 rounded-full bg-primary animate-pulse" : "size-2 rounded-full bg-success"} />
        <Text class="text-xs font-medium text-foreground">{s.active() ? "$ flutter " + s.active() : tr("consoleOutput")}</Text>
      </View>
      <View class="flex-row gap-1">
        <Link id="copy" label={t("copy")} disabled={!s.output()} press={() => void copy(s.output())} />
        <Link id="clear" label={t("clear")} disabled={!s.output()} press={() => s.output.set("")} />
      </View>
    </View>
    <Scroll testID="flutter-console" ref={ref => { scroll = ref }} class="flex-1 min-h-0 bg-[#1a1a1e]">
      <View onLayout={({ bounds }) => scroll?.scrollTo({ y: bounds.size.height, animated: false })}>
        <Text testID="flutter-output" class="select-text py-3 px-[14px] font-mono text-xs leading-5 text-[#cdd6f4]">{s.output() || tr("ready")}</Text>
      </View>
    </Scroll>
  </View>
}

export function createGeneral(client: ModuleClient<Installation, Operations>, current: () => boolean,
  refreshInstalled: () => Promise<boolean>) {
  const state = generalState(client, current, refreshInstalled)
  function page() {
    untracked(state.mount)
    return <View testID="flutter-general" class="flex-1 min-h-0 gap-2.5 pt-0.5 pb-1 overflow-hidden">
      <StatusBar state={state} />
      <View class="flex-1 min-h-0 flex-row gap-2.5 overflow-hidden">
        <Left state={state} />
        <View class="flex-1 min-w-0 gap-2.5 overflow-hidden">
          <CommandCenter state={state} />
          <Console state={state} />
        </View>
      </View>
    </View>
  }
  return { page, pending: () => !!state.active(), dispose: state.dispose }
}
