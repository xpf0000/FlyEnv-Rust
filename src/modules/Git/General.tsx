import { cleanup, effect, Image, openUrl, Scroll, signal, Text, untracked, View } from "nsh"
import { Button, Terminal, Tooltip } from "nsh/base"
import { Action, button, panel, Segments } from "../../components/UI"
import { fail } from "../../core/Notification"
import { locale, t } from "../../lang"
import { terminalFamily } from "../../store/Editor"
import refresh from "../../../assets/icons/icon_refresh.svg"
import type { CommandRow, Detection, Source } from "./Wire"
import type { InstallTerminal } from "./InstallTerminal"

export type GitPage = {
  checking(): boolean
  fetching(): boolean
  checkingAfterInstall(): boolean
  detection(): Detection | undefined
  rows(): CommandRow[]
  source(): Source
  choose(source: Source): void
  refresh(): Promise<boolean>
  terminal: InstallTerminal
}

const clipping = { numberOfLines: 1, textOverflow: "ellipsis" } as const
// Element Plus adds 12px on each side of the original 24px/12px item span.
const fixedItem = "w-[160px] shrink-0 pl-9 pr-6"
const fixedStatus = "w-[120px] shrink-0 px-3"
const flexible = "min-w-0 flex-1 px-3"
const cell = "h-full justify-center"
const text = "text-sm text-foreground"

function RowCell(p: { class: string; text: string; header?: boolean; id?: string }) {
  const clipped = signal(false)
  return <View class={cell + " " + p.class} role={p.header ? "columnheader" : "cell"} testID={p.id}
    tooltip={!p.header && clipped() ?
      <Tooltip testID="git-cell-tip" delay={600} placement="top"
        class="max-w-[480px] rounded border border-border bg-popover px-2 py-1">
        <Text class="text-xs text-popover-foreground">{p.text}</Text>
      </Tooltip> : undefined}>
    <Text class={p.header ? "text-sm text-muted-foreground" : text} style={clipping}
      onTextLayout={({ lines }) => clipped.set(lines[0]?.text !== p.text)}>{p.text}</Text>
  </View>
}

function Checks(p: { data: CommandRow[]; loading: boolean }) {
  return <View testID="git-checks" class="flex-1 min-h-0 relative" role="table" accessibilityState={{ busy: p.loading }}>
    <View class="h-[53px] shrink-0 flex-row border-b border-border" role="row">
      <RowCell class={fixedItem} text="Item" header />
      <RowCell class={fixedStatus} text="Status" header />
      <RowCell class={flexible} text="Command / Path" header />
      <RowCell class={flexible} text="Result" header />
    </View>
    <Scroll class="flex-1 min-h-0">
      <Each of={p.data} key={item => item.label}>{item =>
        <View class="h-[49px] flex-row border-b border-border hover:bg-accent" role="row">
          <RowCell class={fixedItem} text={item().label} />
          <View class={fixedStatus + " " + cell} role="cell">
            <View class={"h-6 self-start items-center justify-center rounded border px-2 " +
              (item().ok ? "border-success/25 bg-success/10" : "border-destructive/25 bg-destructive/10")}>
              <Text class={item().ok ? "text-xs text-success" : "text-xs text-destructive"}>
                {item().ok ? "OK" : "Missing"}
              </Text>
            </View>
          </View>
          <RowCell class={flexible} text={item().value} />
          <RowCell class={flexible} text={item().message}
            id={"git-result-" + item().label.toLowerCase().replaceAll(" ", "-")} />
        </View>
      }</Each>
    </Scroll>
    <If when={p.loading}>
      <View class="absolute inset-0 items-center justify-center bg-card/85">
        <Image src={refresh} class="size-6 animate-spin tint-primary" />
      </View>
    </If>
  </View>
}

function InstallButton(p: {
  id: string
  label: string
  primary: boolean
  disabled: boolean
  onPress(): void
}) {
  return <Button testID={p.id} accessibilityLabel={p.label} onPress={p.onPress} disabled={p.disabled}
    class={button + " px-[15px] h-8 border " +
      (p.primary ? "border-primary bg-primary hover:bg-primary-hover" : "border-border bg-card")}>
    <Text class={p.primary ? "text-sm text-primary-foreground" : "text-sm text-foreground"}>{p.label}</Text>
  </Button>
}

function Install(p: { state: GitPage }) {
  return <View testID="git-missing" class="p-5">
    <View class={"mb-6 h-7 flex-row items-center" + (locale() === "en" ? " gap-3" : "")}>
      <Text class="text-xl font-mono text-foreground">{locale() === "zh-CN" ? "安装" : "Install"}</Text>
      <Button testID="git-website" accessibilityLabel="Git" class="rounded focus-visible:ring-2 focus-visible:ring-ring"
        onPress={() => void openUrl("https://git-scm.com").catch(fail)}>
        <Text class="text-xl font-mono text-primary">Git</Text>
      </Button>
    </View>
    <Text class="mb-2 h-6 text-sm text-foreground">{t("git.installBy")}</Text>
    <Segments id="git-install-sources" joined onCard value={p.state.source()}
      items={[
        { value: "official", title: t("git.official") },
        { value: "brew", title: "Homebrew", disabled: !p.state.detection()?.managers.brew },
        { value: "port", title: "Macports", disabled: !p.state.detection()?.managers.port },
      ]} onChange={source => p.state.choose(source as Source)} />
    <View class="mt-[30px] self-start">
      <InstallButton id="git-install" label={t("install")} primary
        disabled={p.state.checkingAfterInstall()}
        onPress={() => p.state.terminal.start(p.state.source())} />
    </View>
  </View>
}

function TerminalCard(p: { task: InstallTerminal }) {
  let unbind: (() => void) | undefined
  cleanup(() => unbind?.())
  return <>
    <View class="w-full flex-1 min-h-0 overflow-hidden p-5">
      <If when={!!p.task.diagnostic()}>
        <Text class="text-sm text-destructive">{p.task.diagnostic()}</Text>
      </If>
      <If when={p.task.needsResume()}>
        <View class="mb-2 self-start"><Action label={t("retry")} onPress={() => p.task.resume()} /></View>
      </If>
      <Terminal testID="git-install-terminal" class="w-full flex-1 min-h-0 bg-card"
        accessibilityLabel={t("terminal")} cursorClass="bg-foreground/60" scrollback={3000}
        fontFamily={terminalFamily()} fontSize={14} lineHeight={17}
        ref={view => { unbind?.(); unbind = p.task.bind(view) }}
        onData={({ data }) => p.task.write(data)}
        onResize={({ cols, rows }) => p.task.resize(cols, rows)} />
    </View>
    <View class="h-[70px] shrink-0 flex-row items-center gap-3 px-5 border-t border-border">
      <InstallButton id="git-install-finish" label={t(p.task.phase() === "finished" ? "git.confirm" : "cancel")}
        primary={p.task.phase() === "finished"}
        disabled={p.task.phase() !== "finished" && p.task.phase() !== "running"}
        onPress={() => void p.task.finish()} />
      <If when={p.task.exit() !== null && p.task.exit() !== 0}>
        <Text class="text-sm text-destructive">{t("terminalExit", { code: p.task.exit() ?? 1 })}</Text>
      </If>
    </View>
  </>
}

export function General(p: { state: GitPage }) {
  effect(() => { void untracked(p.state.refresh) })
  return <View class={panel} testID="git-environment">
    <View class="h-[59px] shrink-0 flex-row items-center justify-between px-3 border-b border-border">
      <Text class="text-sm text-foreground">Git Environment</Text>
      <Button testID="git-refresh" class={button + " size-8"}
        accessibilityLabel={t("refresh")} disabled={p.state.fetching() || p.state.terminal.active()}
        onPress={() => void p.state.refresh()}>
        <Image src={refresh} class={"size-6 tint-primary " + (p.state.fetching() ? "animate-spin" : "")} />
      </Button>
    </View>
    <If when={p.state.terminal.active()} else={
      <If when={p.state.detection()?.installed === false} else={
        <Checks data={p.state.rows()} loading={p.state.checking() || p.state.fetching()} />
      }>
        <Install state={p.state} />
      </If>
    }>
      <TerminalCard task={p.state.terminal} />
    </If>
  </View>
}
