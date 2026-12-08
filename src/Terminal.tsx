import { cleanup, signal, Text, View } from "nsh"
import { Terminal, type TerminalRef } from "nsh/base"
import { t, type Locale } from "./i18n"
import { Action } from "./ui"

export type TerminalAction = "shell" | "version" | "install" | "uninstall"
type Args = Record<string, unknown>
interface Props {
  action: TerminalAction
  title?: string
  locale: Locale | (() => Locale)
  theme: "light" | "dark" | (() => "light" | "dark")
  invoke: (action: string, args: Args) => Promise<unknown>
  onClose: () => void
  onExit: (code: number) => void
  resumeOnly?: boolean
  confirmed?: boolean
  onOpened?: (id: number) => void
  onEnd?: () => void
  sessionKey?: string
  cwd?: string
  env?: Record<string, string>
}
interface Opened { id: number; pid: number; resumed: boolean }
interface Batch { data: string; next: number; truncated: boolean; more: boolean; finished: boolean; error: string | null; code: number | null; signal: string | null }

export function TerminalPanel(props: Props) {
  let view: TerminalRef | undefined
  let id: number | undefined
  let after = 0
  let disposed = false
  let closing = false
  let timer: ReturnType<typeof setTimeout> | undefined
  let size = { cols: 80, rows: 24 }
  let writeQueue = Promise.resolve()
  const ready = signal(false)
  const error = signal("")
  const exit = signal<number | null>(null)
  const truncated = signal(false)
  const command = props.action === "shell" ? "" :
    props.action === "version" ? "brew --version" : "brew " + props.action + " nginx"
  const failure = (reason: unknown) => {
    if (disposed) return
    const raw = reason instanceof Error ? reason.message : String(reason)
    if (raw === "terminal.brew_busy") {
      error.set(t("busy"))
    } else if (raw.startsWith("terminal.")) {
      const message = t(raw)
      error.set(message === raw ? t("error") + " · " + raw : message)
    } else {
      error.set(raw)
    }
  }
  function send(route: string, data: Args) {
    if (disposed || closing || id === undefined || exit() !== null) return
    // Native bridge calls run on workers. Preserve keyboard and resize order.
    const thisId = id
    writeQueue = writeQueue.then(async () => {
      if (!closing) await props.invoke("terminal." + route, { id: thisId, ...data })
    }).catch(failure)
  }
  async function pump() {
    if (disposed || closing || id === undefined) return
    try {
      const result = await props.invoke("terminal.read", { id, after }) as Batch
      if (disposed || closing) return
      if (result.truncated) {
        view?.reset()
        truncated.set(true)
      }
      if (result.data) view?.write(result.data)
      after = result.next
      if (result.error) error.set(result.error)
      if (result.code !== null && exit() === null) {
        exit.set(result.code)
        props.onExit(result.code)
      }
      if (result.finished) return
      timer = setTimeout(() => { void pump() }, result.more ? 0 : 45)
    } catch (reason) { failure(reason) }
  }
  async function connect() {
    try {
      const launched = await props.invoke("terminal.open", {
        key: props.sessionKey || "flyenv-" + props.action,
        action: props.action,
        // The owner presents the package confirmation before mounting the view.
        confirmed: props.confirmed === true,
        resumeOnly: props.resumeOnly === true,
        ...size, cwd: props.cwd, env: props.env,
      }) as Opened
      props.onOpened?.(launched.id)
      if (disposed) return
      id = launched.id
      ready.set(true)
      send("resize", size)
      view?.focus()
      await pump()
    } catch (reason) { failure(reason) }
  }
  async function end() {
    if (closing || id === undefined) return
    closing = true
    try {
      const result = await props.invoke("terminal.close", { id }) as Batch
      if (exit() === null && result.code !== null) props.onExit(result.code)
      props.onEnd?.()
      props.onClose()
    } catch (reason) {
      closing = false
      failure(reason)
      void pump()
    }
  }
  cleanup(() => {
    disposed = true
    if (timer !== undefined) clearTimeout(timer)
  })
  return <View class="flex-1 min-h-0 min-w-0 rounded-md border border-border bg-card overflow-hidden">
    <View class="min-h-10 flex-row items-center gap-2 border-b border-border px-3 py-1">
      <Text class="flex-1 text-sm font-medium text-foreground">{props.title ?? (command || t("terminal"))}</Text>
      <If when={exit() !== null}><Text class={exit() === 0 ? "text-xs text-success" : "text-xs text-destructive"}>{t("terminalExit", { code: exit() ?? 0 })}</Text></If>
      <Action id="terminal-hide" label={t("terminalHide")} onPress={props.onClose}/>
      <Action id="terminal-end" label={t("terminalEnd")} disabled={!ready()} onPress={() => { void end() }}/>
    </View>
    <If when={error()}><Text class="select-text px-3 py-1 text-xs text-destructive">{error()}</Text></If>
    <If when={truncated()}><Text class="px-3 py-1 text-xs text-muted-foreground">{t("terminalTruncated")}</Text></If>
    <Terminal testID="terminal-surface" accessibilityLabel={t("terminal")} scrollback={3000}
      class="flex-1 min-h-0 bg-card px-2 py-1" cursorClass="bg-foreground/60" fontSize={14} lineHeight={17}
      ref={r => { if (!view) { view = r; void connect() } }}
      onData={({ data }) => send("write", { data })}
      onResize={({ cols, rows }) => {
        size = { cols: Math.min(1000, Math.max(1, cols)), rows: Math.min(500, Math.max(1, rows)) }
        send("resize", size)
      }}/>
  </View>
}

export default TerminalPanel
