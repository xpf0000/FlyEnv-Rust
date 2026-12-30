import type { NoteIdentity } from "../../../core/Module/VersionPreferences"
import { Clipboard, cleanup, computed, effect, Image, List, openUrl, platform, reduceMotion, signal, Text, untracked, View } from "nsh"
import { Button, Progress, Terminal, Tooltip, type TerminalRef } from "nsh/base"
import { commands, loadCommands, managed, profileProblem, repairProfiles } from "../../../components/ServiceManager/Commands"
import { Action, button, Empty, Header, panel, Segments, Tip } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import { TableSearch } from "../../../components/UI/TableSearch"
import { fail, notify } from "../../../core/Notification"
import { locale, t } from "../../../lang"
import { terminalFamily } from "../../../store/Editor"
import { copyCommand } from "./Copy"
import type { LocalVersion, ManagerSource } from "../Wire"
import type { Manager } from "./Manager"
import { Versions } from "./State"

const prefix = "node-versions-"
const spin = () => reduceMotion() ? "" : " animate-spin"
function Busy() {
  return <Image src={icon("icon_refresh")} class={"size-[15px] tint-muted-foreground" + spin()} accessibilityLabel={t("loading")} />
}

function TerminalView(p: { manager: Manager }) {
  const task = p.manager
  let display: TerminalRef | undefined
  let detach: (() => void) | undefined
  cleanup(() => detach?.())
  const finished = () => task.phase() === "finished"
  const recover = () => task.phase() === "unknown"
  const label = () => t(recover() ? "nodeVersions.reconnect" : finished() ? "nodeVersions.ok" :
    task.canceling() ? "nodeVersions.canceling" : "cancel")
  return <View class="flex-1 min-h-0" testID={prefix + task.tool + "-task"}>
    <View class="flex-1 min-h-0 p-5">
      <Terminal testID={prefix + "terminal"} accessibilityLabel={task.tool}
        class="flex-1 min-h-0 bg-card" cursorClass="bg-foreground/60"
        fontFamily={terminalFamily()} fontSize={14} lineHeight={17} scrollback={3000}
        ref={r => {
          if (display === r) return
          detach?.()
          display = r
          detach = task.bind(r)
        }}
        onData={({data}) => task.write(data)}
        onResize={({cols, rows}) => task.resize(cols, rows)} />
    </View>
    <View class="h-[69px] border-t border-border flex-row items-center px-5">
      <Button testID={prefix + "end"} accessibilityLabel={label()} onPress={task.end}
        disabled={task.phase() === "closing" || (!recover() && task.canceling())}
        class={button + " h-8 px-[15px] border rounded " +
          (finished() || recover() ? "border-primary bg-primary hover:bg-primary-hover" : "border-border")}>
        <Text class={finished() || recover() ? "text-sm text-primary-foreground" : "text-sm text-foreground"}>{label()}</Text>
      </Button>
    </View>
  </View>
}

function Installer(p: { manager: Manager }) {
  const task = p.manager
  const url = task.tool === "fnm" ? "https://github.com/Schniz/fnm" : "https://github.com/nvm-sh/nvm"
  const available = (source: ManagerSource) => source === "shell" || !!task.status()?.[source]
  return <View class="p-5" testID={prefix + task.tool + "-missing"}>
    <View class="flex-row items-center h-7 mb-6">
      <Text class={"text-xl font-mono text-foreground" + (locale() === "zh-CN" ? "" : " mr-3")}>{t("install")}</Text>
      <Button testID={prefix + "homepage"} accessibilityLabel={url} onPress={() => void openUrl(url).catch(fail)}>
        <Text class="text-xl font-mono text-primary">{task.tool}</Text>
      </Button>
    </View>
    <Text class="text-sm text-foreground h-[22px] mb-2">{t("nodeVersions.installation")}</Text>
    <Segments joined onCard id={prefix + "sources"} value={task.source()}
      items={[{ value: "shell", title: t("nodeVersions.official") },
        { value: "brew", title: "Homebrew", disabled: !available("brew") },
        { value: "port", title: "Macports", disabled: !available("port") }]}
      onChange={v => {
        if ((v === "shell" || v === "brew" || v === "port") && available(v)) task.source.set(v)
      }} />
    <Button testID={prefix + "installer"} class={button + " mt-[30px] h-8 px-[15px] self-start rounded bg-primary hover:bg-primary-hover"}
      accessibilityLabel={t("install")} disabled={!available(task.source()) || task.busy()} onPress={() => void task.run("installTool")}>
      <Text class="text-sm text-primary-foreground">{t("install")}</Text>
    </Button>
  </View>
}

async function copy(command: string) {
  try {
    const result = await Clipboard.writeText(command)
    notify(result === "failed" ? "clipboardError" : "copied", undefined, result === "failed")
  } catch (error) { fail(error) }
}

const heading = "text-sm font-semibold text-muted-foreground"
const cell = "flex-1 min-w-0 items-center justify-center"
type Row = { version: string; local?: LocalVersion }

function VersionRow(p: { row: Row; state: Versions; manager?: Manager }) {
  const state = p.state
  const hover = signal(false)
  const version = () => p.row.version
  const id = (name: string) => prefix + name + "-" + version()
  const installed = () => !!p.row.local || !!p.manager?.status()?.versions.includes(version())
  const current = () => p.manager ? p.manager.status()?.current === version() : !!p.row.local && p.row.local.bin === state.current()
  const external = () => platform.os !== "windows" && !!p.row.local && current() && !managed(p.row.local.bin)
  const switching = () => !p.manager && state.switching() === version()
  const progress = () => p.manager ? undefined : state.tasks()[version()]
  const command = () => copyCommand(p.manager?.tool ?? "default", version(), state.local()?.root ?? "", p.row.local, platform.os === "windows")
  const unavailable = () => !!p.row.local && !p.row.local.removalIdentity
  const activate = () => {
    if (p.manager) void p.manager.run("default", version())
    else if (p.row.local) void state.switchTo(p.row.local)
  }
  const change = () => {
    if (p.manager) void p.manager.run(installed() ? "uninstall" : "install", version())
    else void state.change(p.row)
  }
  const action = () => t(installed() ? "uninstall" : "install")
  return <View testID={id("row")} class="flex-row items-center border-b border-border/60 hover:bg-dropdown-focus h-[59px]"
    onMouseEnter={() => hover.set(true)} onMouseLeave={() => hover.set(false)}>
    <View class="flex-1 min-w-0 flex-row items-center">
      <Button testID={id("copy")} class="group ml-[62px] px-3 h-[28.5px] justify-center focus-visible:outline"
        tooltip={installed() ? <Tooltip placement="top" delay={600} class="rounded bg-foreground px-3 py-1.5">
          <Text class="text-base text-card dark:text-onboarding-card" style={{ lineHeight: 20 }}>{command()}</Text>
        </Tooltip> : undefined}
        accessibilityLabel={t("copy") + " " + version()} onPress={() => void copy(command())}>
        <Text class={"text-sm " + (current() ? "text-primary" : "text-foreground") +
          (installed() ? " group-hover:text-[#fdab1f]" : "")}>{version()}</Text>
      </Button>
    </View>
    <View class={cell}>
      <If when={switching()}><Busy /></If>
      <If when={!switching() && installed()}>
        <Button testID={id("current")} class={"size-8 items-center justify-center focus-visible:outline " +
          (current() || (hover() && (!!p.manager || !state.switching())) ? "" : "opacity-0 focus-visible:opacity-100")}
          tooltip={external() ? <Tip text={t("nodeVersions.external")} fileTool /> : undefined}
          disabled={p.manager ? current() || p.manager.busy() : external() || !!state.switching() || !!progress() || commands.unavailable()}
          accessibilityLabel={t(current() ? "nodeVersions.current" : "nodeVersions.set") + " " + version()}
          onPress={activate}>
          <Image src={icon("select")} class={"size-[17px] " + (current() ? "tint-primary" : "tint-muted-foreground")} />
        </Button>
      </If>
    </View>
    <View class={cell}>
      <If when={installed()}>
        <Image src={icon("select")} class="size-[17px] tint-success" accessibilityLabel={t("installed") + " " + version()} />
      </If>
      <If when={!installed() && progress()?.percent != null}>
        <View class="w-full flex-row items-center gap-4 px-3">
          <View class="flex-1">
            <Progress value={progress()?.percent ?? 0} accessibilityLabel={version()}
              trackClass="h-1.5 rounded-full bg-border" indicatorClass="h-full rounded-full bg-primary" />
          </View>
          <Text testID={id("progress")} class="w-10 text-sm text-foreground">{Math.round(progress()?.percent ?? 0) + "%"}</Text>
        </View>
      </If>
    </View>
    <View class="w-[140px] items-center">
      <If when={!!progress()} else={
        <Button testID={id("change")} accessibilityLabel={action() + " " + version()} onPress={change}
          disabled={unavailable() || switching() || p.manager?.busy()} class="h-8 px-2 justify-center focus-visible:outline">
          <Text class={unavailable() ? "text-sm text-muted-foreground" : "text-sm text-primary"}>{action()}</Text>
        </Button>
      }><Busy /></If>
    </View>
  </View>
}

function VersionTable(p: { state: Versions; manager?: Manager }) {
  const state = p.state
  const search = p.manager?.search ?? state.search
  const rows = computed(state.rows)
  return <View class="flex-1 min-h-0 mr-1.5">
    <View class="h-[59px] flex-row items-center border-b border-border/60">
      <View class="flex-1 min-w-0 flex-row items-center gap-5">
        <Text class={heading + " ml-3"}>{t("version")}</Text>
        <View class="flex-1 min-w-0 flex-row pr-3">
          <TableSearch compact prefix={prefix} value={search()} change={search.set} />
        </View>
      </View>
      <Text class={heading + " flex-1 text-center"}>{t("nodeVersions.current")}</Text>
      <Text class={heading + " flex-1 text-center"}>{t("nodeVersions.state")}</Text>
      <Text class={heading + " w-[140px] text-center"}>{t("action")}</Text>
    </View>
    <If when={!!rows().length} else={<Empty label={t(state.remoteLoading() ? "loading" : "empty")} />}>
      <List testID={prefix + "list"} class="flex-1 min-h-0" accessibilityLabel={t("versions")} each={rows()}
        estimatedItemSize={59} keyExtractor={row => row.version}>
        {row => <VersionRow row={row()} state={state} manager={p.manager} />}
      </List>
    </If>
  </View>
}

function Segment(p: { state: Versions; manager?: Manager }) {
  const state = p.state
  const task = p.manager
  const error = () => task ? task.error() : state.localError()
  const ready = () => task ? task.status()?.installed : !!state.local()
  return <View class="flex-1 min-h-0">
    <If when={!!error()}><Text class="px-5 py-2 text-sm text-destructive select-text">{error()}</Text></If>
    <If when={!!task?.visible()} else={<>
      <If when={!!state.remoteError()}><Text class="px-5 py-2 text-sm text-destructive">{state.remoteError()}</Text></If>
      <If when={!task && (!!profileProblem() || commands.unavailable())}>
        <View class="px-5 py-2 flex-row items-center gap-2">
          <Text class="flex-1 text-sm text-destructive">{profileProblem()}</Text>
          <Action label={t(commands.unavailable() ? "commands.retryRead" : "commands.retry")}
            onPress={() => void (commands.unavailable() ? loadCommands() : repairProfiles())} />
        </View>
      </If>
      <If when={ready()}><VersionTable state={state} manager={task} /></If>
      <If when={!!task && task.status()?.installed === false}><Installer manager={task!} /></If>
      <If when={!ready() && (task ? task.loading() : state.loading())}><Empty label={t("loading")} /></If>
    </>}>
      <TerminalView manager={task!} />
    </If>
  </View>
}

export function versionsTab(installed: () => Promise<boolean>, forget: (bin: string, row?: NoteIdentity) => Promise<void>) {
  const state = new Versions(installed, forget)
  const busy = () => state.manager()?.busy() ?? state.loading()
  const loading = () => state.manager()?.loading() ?? state.loading()
  const page = () => {
    effect(() => untracked(state.enter))
    return <View class={panel}>
      <Header right={<Button testID={prefix + "refresh"} accessibilityLabel={t("refresh")} class={button + " size-8"}
        busy={loading()} disabled={busy()} onPress={state.refresh}>
        <Image src={icon("icon_refresh")} class={"size-6 tint-foreground" + (loading() ? spin() : "")} />
      </Button>}>
        <Segments onCard id={prefix + "tools"} joined="small" value={state.selected()} onChange={state.choose}
          items={platform.os === "windows" ? [{value:"default",title:"FlyEnv"}]
            : [{value:"default",title:"FlyEnv"},{value:"fnm",title:"fnm"},{value:"nvm",title:"nvm"}]} />
      </Header>
      <Each of={[state.selected()]} key={tool => tool}>
        {tool => <Segment state={state} manager={tool() === "default" ? undefined : tool() === "fnm" ? state.fnm : state.nvm} />}
      </Each>
    </View>
  }
  return { tab: {id: "versions", title: () => t("versions"), page}, state }
}
