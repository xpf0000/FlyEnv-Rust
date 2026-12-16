import { Scroll, signal, Text, View, type JSX } from "nsh"
import { Button, Editor, Tooltip } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Action, Field, button, font, panel } from "../../components/UI"
import { t } from "../../lang"
import { androidState, tr, type AndroidState } from "./AndroidState"
import type { Operations } from "./Wire"

const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const
const row = "min-h-[49px] flex-row items-center border-b border-border"
const card = "mt-4 rounded border border-border overflow-hidden"
const muted = "text-xs text-foreground/70"
const prefix = "flutter-android-"

function Control(p: {
  id: string; label: string; disabled?: boolean; primary?: boolean; link?: boolean; warning?: boolean
  onPress: () => void
}) {
  return <Button testID={prefix + p.id} accessibilityLabel={p.label}
    class={button + " h-6 shrink-0 " + (p.link ? "" :
      "rounded px-[11px] border " + (p.primary ? "bg-primary border-primary hover:bg-primary-hover" : "bg-card border-input"))}
    disabled={p.disabled} onPress={p.onPress}>
    <Text class={"text-xs " + (p.primary ? "text-primary-foreground" : p.warning ? "text-brew-warning" :
      "text-foreground hover:text-primary")}>{p.label}</Text>
  </Button>
}

function Heading(p: {
  title: string; summary?: string; id?: string; loading?: boolean; refresh?: () => void; children?: JSX.Element
}) {
  return <View class="h-[53px] flex-row items-center justify-between px-3 border-b border-border">
    <View class="flex-row items-center gap-3">
      <Text class={font}>{p.title}</Text>
      <If when={!!p.summary}><Text class={font + " opacity-70"}>{p.summary}</Text></If>
    </View>
    <If when={!!p.refresh}>
      <Button class={button + " h-7 px-1"} testID={prefix + p.id} accessibilityLabel={t("refresh")}
        disabled={p.loading} onPress={() => p.refresh?.()}>
        <Text class={font + " hover:text-primary"}>{t("refresh")}</Text>
      </Button>
    </If>
    {p.children}
  </View>
}

function Cell(p: { id?: string; label: string; width?: string; heading?: boolean; middle?: boolean; small?: boolean }) {
  return <View testID={p.id} class={"min-w-0 justify-center px-3 " + (p.width ?? "flex-1") + (p.middle ? " items-center" : "")}
    tooltip={<Tooltip class="rounded bg-popover p-2 border border-border" delay={500}>
      <Text class="text-xs text-popover-foreground">{p.label}</Text></Tooltip>}>
    <Text class={p.heading ? "text-sm font-semibold text-muted-foreground" :
      p.small ? "text-xs text-foreground" : font} style={clip}>{p.label}</Text>
  </View>
}

function Badge(p: { label: string; color: "ok" | "danger" | "warning" | "unknown" }) {
  const bg = () => p.color === "ok" ? "bg-success-alert border-success-label/25" :
    p.color === "danger" ? "bg-error-alert border-error-label/25" :
    p.color === "warning" ? "bg-brew-warning/10 border-brew-warning/25" : "bg-muted border-border"
  const fg = () => p.color === "ok" ? "text-success-label" : p.color === "danger" ?
    "text-error-label" : p.color === "warning" ? "text-brew-warning" : "text-muted-foreground"
  return <View class={"h-6 px-2.5 justify-center rounded border " + bg()}>
    <Text class={"text-xs " + fg()}>{p.label}</Text>
  </View>
}

function Loading(p: { title: string; wide?: boolean }) {
  return <View class="p-3 border border-border rounded-lg bg-muted/50">
    <Text class="text-xs text-muted-foreground mb-2.5">{p.title}</Text>
    <View class="gap-2.5">
      <Each of={p.wide ? [1, 2, 3, 4] : [1, 2]} key={n => n}>{() =>
        <View class={p.wide ? "flex-row gap-5" : "flex-row gap-3.5"}>
          <View class="h-3.5 flex-1 rounded bg-border animate-pulse" />
          <View class="h-3.5 flex-1 rounded bg-border animate-pulse" />
          <If when={!p.wide}><View class="h-3.5 flex-1 rounded bg-border animate-pulse" /></If>
        </View>}
      </Each>
    </View>
  </View>
}

function Guidance(p: { state: AndroidState }) {
  return <View testID={prefix + "missing"} class="mb-4 rounded px-4 py-2 flex-row items-center gap-3 bg-brew-warning/10">
    <View class="size-6 items-center justify-center bg-brew-warning rounded-full">
      <Text class="font-bold text-base text-card">!</Text>
    </View>
    <View class="flex-1">
      <Text class="text-base text-brew-warning leading-6">{tr("missing")}</Text>
      <Text class="text-sm text-brew-warning leading-6">{tr("hint")}</Text>
      <View class="my-2 flex-row flex-wrap gap-5">
        <Each of={["studio", "tools"] as const} key={key => key}>{key =>
          <Button class={button} testID={prefix + key()} accessibilityLabel={tr(key())}
            onPress={() => void p.state.guide(key() === "studio" ? "/install" : "#command-tools")}>
            <Text class="text-sm text-primary">{tr(key())}</Text>
          </Button>}
        </Each>
      </View>
      <Text class="text-sm text-brew-warning leading-6">{tr("after")}</Text>
    </View>
  </View>
}

// Element Plus keeps fixed columns and scrolls when the flexible
// column reaches its minimum. Keep vertical scrolling on the outer page.
function TableViewport(p: { id: string; rows: number; children: JSX.Element }) {
  const width = signal(0)
  const height = () => 49 + (p.rows ? 49 * p.rows : p.id === "devices" ? 60 : 0)
  return <View onLayout={({ bounds }) => width.set(bounds.size.width)}>
    <Scroll testID={prefix + p.id + "-table"} horizontal bounces={false} style={{ height: height() }}>
      <View style={{ height: height(), width: Math.max(width(), p.id === "devices" ? 730 : 780) }}>
        {p.children}
      </View>
    </Scroll>
  </View>
}

function Readiness(p: { state: AndroidState }) {
  const s = p.state
  const data = s.readiness.data
  return <>
    <If when={!s.readiness.loading() && data()?.checks.some(c => c.key === "sdk" && !c.ok)}>
      <Guidance state={s} />
    </If>
    <View class="mb-4 border-x border-t border-border">
      <Each of={["ANDROID_HOME", "ANDROID_SDK_ROOT", "JAVA_HOME"] as const} key={key => key}>{key =>
        <View class="flex-row border-b border-border min-h-8">
          <View class="w-[40%] shrink-0 justify-center border-r border-border px-2 bg-muted">
            <Text class="text-xs font-semibold text-foreground">{key()}</Text>
          </View>
          <Text class="flex-1 px-2 py-1.5 text-xs text-foreground select-text">{data()?.env[key()] || "-"}</Text>
        </View>}
      </Each>
    </View>
    <View class="mb-4 flex-row flex-wrap gap-x-5 gap-y-2">
      <Control id="set-sdk-env" label="Fix SDK Env" disabled={s.fixing()} onPress={() => void s.fix("set-sdk-env")} />
      <Control id="add-platform-tools-path" label="Fix PATH (platform-tools)" disabled={s.fixing()} onPress={() => void s.fix("add-platform-tools-path")} />
      <Control id="all" label="Run All Auto-fix" primary disabled={s.fixing()} onPress={() => void s.fix("all")} />
      <Control id="open-sdk" label="Open Android SDK" disabled={!s.sdk()} onPress={() => void s.open(s.sdk())} />
    </View>
    <If when={!s.readiness.loading()} else={<Loading title="Fetching Android toolchain details..." wide />}>
      <TableViewport id="readiness" rows={data()?.checks.length ?? 0}>
        <View class={row}>
          <Cell label="Status" width="w-[120px]" heading middle />
          <Cell label="Component" width="w-[200px]" heading />
          <Cell id="flutter-android-detected" label="Detected Value" heading />
          <Cell label="Hint" width="w-[320px]" heading />
        </View>
        <Each of={data()?.checks ?? []} key={check => check.key}>{check =>
          <View testID={prefix + "check-" + check().key} class={row + " hover:bg-accent"}>
            <View class="w-[120px] items-center">
              <Badge label={check().ok ? "OK" : "Missing"} color={check().ok ? "ok" : "danger"} />
            </View>
            <Cell label={check().label} width="w-[200px]" />
            <Cell label={check().value} />
            <Cell label={check().hint} width="w-[320px]" />
          </View>}
        </Each>
      </TableViewport>
    </If>
  </>
}

function Devices(p: { state: AndroidState }) {
  const s = p.state
  const data = s.devices.data
  const summary = () => data()?.summary
  return <View class={card} testID={prefix + "devices"}>
    <Heading title="ADB Devices" id="devices-refresh" loading={s.devices.loading()} refresh={() => void s.devices.load()}
      summary={summary()?.total ? summary()!.online + "/" + summary()!.total + " online" : "No devices"} />
    <View class="p-4">
      <Text class={muted + " mb-3"}>{"ADB: " + (data()?.adbPath || "-")}</Text>
      <If when={!s.devices.loading()} else={<Loading title="Fetching ADB devices..." />}>
        <TableViewport id="devices" rows={data()?.devices.length ?? 0}>
        <View class={row}>
            <Cell label="Device ID" width="w-[220px]" heading />
            <Cell label="Status" width="w-[140px]" heading middle />
            <Cell label="Details" heading />
            <Cell label="Actions" width="w-[290px]" heading middle />
          </View>
          <Each of={data()?.devices ?? []} key={device => device.id}>{device =>
            <View class={row + " hover:bg-accent"}>
              <View class="w-[220px] flex-row items-center">
                <Cell label={device().id} />
                <If when={device().id === data()?.targetDevice}><Badge label="Target" color="ok" /></If>
              </View>
              <View class="w-[140px] items-center">
                <Badge label={device().status} color={device().status === "device" ? "ok" :
                  ["offline", "unauthorized"].includes(device().status) ? "danger" : "warning"} />
              </View>
              <Cell label={device().meta} />
              <View class="w-[290px] flex-row items-center justify-center gap-3">
                <Control link id={"target-" + device().id} label="Set as Target"
                  disabled={s.acting() || device().id === data()?.targetDevice} onPress={() => void s.device("set-target", device().id)} />
                <Control link warning id={"disconnect-" + device().id} label="Disconnect" disabled={s.acting()}
                  onPress={() => void s.device("disconnect", device().id)} />
                <Control link id={"info-" + device().id} label="Open Device Info" disabled={s.acting()}
                  onPress={() => void s.device("info", device().id)} />
              </View>
            </View>}
          </Each>
          <If when={!data()?.devices.length}>
            <View class="h-[60px] items-center justify-center border-b border-border">
              <Text class="text-sm text-muted-foreground">{tr("empty")}</Text>
            </View>
          </If>
      </TableViewport>
      </If>
    </View>
  </View>
}

function Report(p: { id: string; value: string; placeholder: string; tall?: boolean }) {
  return <View class={"overflow-hidden border border-input rounded px-[10px] py-[5px] " +
    (p.tall ? "h-[262px]" : "mt-3 h-[178px]")}>
    <Editor readOnly testID={prefix + p.id} accessibilityLabel={p.placeholder} value={p.value}
      class="flex-1 text-foreground" placeholder={p.placeholder} fontSize={14} lineHeight={21}
      softWrap lineNumbers={false} />
  </View>
}

function Doctor(p: { state: AndroidState }) {
  const s = p.state
  const data = s.doctor.data
  const summary = () => {
    const value = data()?.summary
    return value?.total ? value.ok + "/" + value.total + " ok, " + value.warning + " warning, " +
      value.error + " error" : "No checks"
  }
  return <View class={card} testID={prefix + "doctor"}>
    <Heading title="Flutter Doctor" id="doctor-refresh" summary={summary()} loading={s.doctor.loading()}
      refresh={() => void s.doctor.load()}>
      <Button testID={prefix + "doctor-copy"} class={button + " h-7"} accessibilityLabel="Copy Report"
        disabled={!data()?.raw} onPress={() => void s.copy()}>
        <Text class={font + " hover:text-primary"}>Copy Report</Text>
      </Button>
    </Heading>
    <View class="p-4">
      <Text class={muted + " mb-3"}>{"Flutter: " + (data()?.flutterBin || "-")}</Text>
      <If when={!s.doctor.loading() && !!data()?.message && !data()?.items.length}>
        <Text class="mb-3 rounded bg-brew-warning/10 px-4 py-2 text-sm text-brew-warning">{data()?.message}</Text>
      </If>
      <If when={!s.doctor.loading()} else={<Loading title="Running flutter doctor..." />}>
        <View class={row}>
          <Cell label="Status" heading middle width="w-[140px]" />
          <Cell label="Component" heading width="flex-1 min-w-[260px]" />
          <Cell label="Details" heading />
        </View>
        <Each of={s.checks()} key={(_, i) => i}>{check =>
          <View class={row + " hover:bg-accent"}>
            <View class="w-[140px] items-center">
              <Badge label={check().status} color={check().status === "error" ? "danger" :
                check().status === "ok" ? "ok" : check().status === "warning" ? "warning" : "unknown"} />
            </View>
            <Cell label={check().title} width="flex-1 min-w-[260px]" />
            <Cell label={check().details.join("\n") || "-"} small />
          </View>}
        </Each>
        <If when={!s.checks().length}>
          <View class="h-[60px] justify-center items-center border-b border-border">
            <Text class={muted}>No parsed doctor checks. Use Copy Report for full output.</Text>
          </View>
        </If>
      </If>
      <If when={!!data()?.raw}>
        <Report id="doctor-raw" value={data()?.raw ?? ""} placeholder="Flutter doctor raw output" />
      </If>
    </View>
  </View>
}

function QuickActions(p: { state: AndroidState }) {
  const s = p.state
  return <View class={card}>
    <Heading title="Flutter Quick Actions" />
    <View class="p-4">
      <View class="mb-3 flex-row items-center gap-2">
        <Field id={prefix + "project"} value={s.project()} onChange={s.project.set}
          placeholder="Select Flutter project directory" />
        <Action id={prefix + "browse"} label="Browse" onPress={() => void s.browse()} />
        <Action id={prefix + "open"} label="Open" disabled={!s.project()} onPress={() => void s.open(s.project())} />
      </View>
      <View class="mb-3 flex-row flex-wrap gap-x-5 gap-y-2">
        <Control id="run" label="flutter run" primary disabled={s.running()} onPress={() => void s.run("run")} />
        <Control id="build-apk" label="flutter build apk" disabled={s.running()} onPress={() => void s.run("build-apk")} />
        <Control id="build-appbundle" label="flutter build appbundle" disabled={s.running()}
          onPress={() => void s.run("build-appbundle")} />
      </View>
      <Report id="output" value={s.log()} placeholder="Command output will appear here" tall />
    </View>
  </View>
}

export function createAndroid(client: ModuleClient<Installation, Operations>, current: () => boolean) {
  const state = androidState(client, current)
  const summary = () => state.readiness.data()?.summary
  function page() {
    state.refresh()
    return <View class={panel}>
      <Heading title="Android Toolchain" id="refresh" loading={state.readiness.loading()}
        refresh={() => void state.readiness.load()}
        summary={summary()?.total ? summary()!.passed + "/" + summary()!.total + " ready" : "No data yet"} />
      <View class="flex-1 min-h-0 overflow-hidden p-5">
        <Scroll testID={prefix + "scroll"} class="flex-1 min-h-0">
          <Readiness state={state} />
          <Devices state={state} />
          <Doctor state={state} />
          <QuickActions state={state} />
        </Scroll>
      </View>
    </View>
  }
  return { page, pending: state.pending, dispose: state.dispose }
}
