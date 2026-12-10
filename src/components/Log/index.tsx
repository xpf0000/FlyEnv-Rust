import { cleanup, Clipboard, keymap, signal, Text, View } from "nsh"
import { Editor, type EditorRef } from "nsh/base"
import type { LogChunk, LogCursor } from "../../bridge"
import { LogOverview } from "./Overview"
import { notify } from "../../core/Notification"
import { t } from "../../lang/index"
import {
  Action,
  Check,
  confirm,
  Empty,
  editorLook,
  Field,
  footer,
  IconButton,
  panel,
} from "../UI/index"

export function LogView(p: {
  editorId: string
  label: string
  read(cursor?: LogCursor): Promise<LogChunk>
  reveal(): Promise<void>
  clear(): Promise<unknown>
  fail(error: unknown): void
}) {
  let editor!: EditorRef
  let cursor: LogCursor | undefined
  let alive = true
  let inFlight = false
  let pendingReset = false
  let generation = 0
  const text = signal("")
  const path = signal("")
  const exists = signal(false)
  const query = signal("")
  const tools = signal(false)
  const follow = signal(false)
  const loaded = signal(false)
  const clearing = signal(false)
  const readError = signal("")
  const available = () => loaded() && exists() && !readError() && !clearing()
  const visible = signal({ first: 0, last: 0 })
  let scrollGeneration = 0
  const onScroll = async () => {
    const current = ++scrollGeneration
    const range = await editor?.visibleRange()
    if (alive && current === scrollGeneration && range) {
      visible.set({ first: range.start.line, last: range.end.line })
    }
  }
  const end = () => {
    const lines = text().split("\n")
    editor?.revealPosition(
      { line: lines.length - 1, column: lines[lines.length - 1].length },
      false,
    )
  }

  const refresh = async (reset = false) => {
    if (!alive) return
    if (reset) {
      pendingReset = true
      generation++
    }
    if (inFlight || clearing()) return
    if (pendingReset) cursor = undefined
    const full = pendingReset || !cursor
    pendingReset = false
    const gen = generation
    inFlight = true
    try {
      const result = await p.read(cursor)
      if (!alive || gen !== generation) return
      cursor = result.cursor ?? undefined
      path.set(result.path)
      exists.set(result.exists)
      loaded.set(true)
      readError.set("")
      if (!result.exists) {
        text.set("")
        tools.set(false)
        return
      }
      if (!full && !result.reset && !result.text) return
      const next = (result.reset || full ? result.text : text() + result.text).slice(-192 * 1024)
      if (next !== text()) {
        text.set(next)
        setTimeout(() => { if (alive && exists()) void onScroll() }, 0)
        if (follow())
          setTimeout(() => {
            if (alive && follow()) end()
          }, 0)
      }
    } catch (error) {
      if (alive && gen === generation && String(error) !== readError()) {
        readError.set(String(error))
        p.fail(error)
      }
    } finally {
      inFlight = false
      if (alive && pendingReset && !clearing()) void refresh()
    }
  }

  const clear = async () => {
    if (!available()) return
    const target = path()
    clearing.set(true)
    try {
      if (!(await confirm(t("clear"), t("clearLog", { path: target })))) return
      if (!alive || path() !== target) return
      generation++
      await p.clear()
      if (alive) {
        text.set("")
        notify("logCleared")
        pendingReset = true
      }
    } catch (error) {
      if (alive) p.fail(error)
    } finally {
      clearing.set(false)
      if (pendingReset) void refresh()
    }
  }
  const copy = async () => {
    try {
      const result = await Clipboard.writeText(text())
      if (result === "failed") notify("clipboardError", undefined, true)
      else notify("copied")
    } catch (error) {
      p.fail(error)
    }
  }

  keymap.bind("mod+f", () => {
    if (available()) tools.set(true)
  })
  void refresh(true)
  const clock = setInterval(() => void refresh(), 850)
  cleanup(() => {
    alive = false
    clearInterval(clock)
  })
  return (
    <View class={panel}>
      <View class="min-h-0 flex-1 p-2">
        <If
          when={!!readError()}
          else={
            <If
              when={loaded() && exists()}
              else={<Empty label={t(loaded() ? "missingLog" : "loading")} />}
            >
              <View class="flex-1 min-h-0 flex-row" onLayout={() => void onScroll()}>
                <Editor
                  ref={editor}
                  testID={p.editorId}
                  value={text()}
                  readOnly
                  lineNumbers
                  softWrap
                  language="flyenv-log-ini"
                  onScroll={() => void onScroll()}
                  scrollBeyondLastLine={false}
                  search={{ query: tools() ? query() : "" }}
                  onFindWithSelection={({ query: selection }) => {
                    query.set(selection)
                    tools.set(true)
                  }}
                  accessibilityLabel={p.label}
                  {...editorLook}
                />
                <If when={!!text()}>
                  <LogOverview
                    text={text()}
                    first={visible().first}
                    last={visible().last}
                    jump={(line) => editor?.revealPosition({ line, column: 0 }, true)}
                  />
                </If>
              </View>
            </If>
          }
        >
          <Text class="select-text text-destructive">{readError()}</Text>
        </If>
      </View>
      <If when={tools() && available()}>
        <View class={footer}>
          <Text class="select-text text-xs text-muted-foreground" style={{ numberOfLines: 1 }}>{path()}</Text>
          <Field
            id="log-search"
            autoFocus
            placeholder={t("search")}
            value={query()}
            onChange={(v) => query.set(v)}
            onSubmit={() => editor?.run("findNext")}
          />
          <Action label={t("next")} disabled={!query()} onPress={() => editor?.run("findNext")} />
          <Action label={t("copy")} disabled={!text()} onPress={() => void copy()} />
          <Check
            label={t("follow")}
            checked={follow()}
            onChange={(value) => {
              follow.set(value)
              if (value) end()
            }}
          />
        </View>
      </If>
      <View class={footer}>
        <IconButton
          id="log-reveal"
          name="FolderOpened"
          fileTool
          label={t("revealLog")}
          disabled={!available()}
          onPress={() => void p.reveal().catch(p.fail)}
        />
        <IconButton
          id="log-refresh"
          name="Refresh"
          fileTool
          label={t("refresh")}
          disabled={!available()}
          onPress={() => void refresh(true)}
        />
        <IconButton
          id="log-clear"
          name="Notebook"
          fileTool
          label={t("clear")}
          disabled={!available()}
          onPress={() => void clear()}
        />
        <View class="flex-1" />
        <IconButton
          id="log-tools"
          name="more1"
          label={t("logTools")}
          disabled={!available()}
          onPress={() => tools.set(!tools())}
        />
      </View>
    </View>
  )
}
