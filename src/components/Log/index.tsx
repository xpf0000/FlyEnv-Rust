import { cleanup, Clipboard, signal, Text, View } from "nsh"
import { Editor, type EditorRef } from "nsh/base"
import type { LogChunk } from "../../bridge"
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
  read(cursor?: Record<string, unknown>): Promise<LogChunk>
  clear(): Promise<unknown>
  fail(error: unknown): void
}) {
  let editor!: EditorRef,
    cursor: Record<string, unknown> | undefined,
    alive = true,
    inFlight = false,
    lastError = ""
  const text = signal(""),
    path = signal(""),
    exists = signal(false),
    query = signal(""),
    follow = signal(true),
    loaded = signal(false),
    clearing = signal(false)
  let generation = 0
  const refresh = async (reset = false) => {
    if (reset) {
      cursor = undefined
      generation++
    }
    if (inFlight || !alive || clearing()) return
    const gen = generation
    inFlight = true
    try {
      const result = await p.read(cursor)
      if (!alive || gen !== generation) return
      cursor = result.cursor ?? undefined
      path.set(result.path)
      exists.set(result.exists)
      loaded.set(true)
      if (!result.reset && !reset && !result.text) return
      const next = (result.reset || reset ? result.text : text() + result.text).slice(-192 * 1024)
      if (next !== text()) {
        text.set(next)
        if (follow() && next) {
          const lines = next.split("\n")
          setTimeout(() => {
            if (alive && follow())
              editor?.revealPosition(
                { line: lines.length - 1, column: lines[lines.length - 1].length },
                false,
              )
          }, 0)
        }
      }
      lastError = ""
    } catch (err) {
      if (alive && String(err) !== lastError) {
        p.fail(err)
        lastError = String(err)
      }
    } finally {
      inFlight = false
    }
  }
  const clear = async () => {
    if (clearing() || !(await confirm(t("clear"), t("clearLog", { path: path() })))) return
    clearing.set(true)
    generation++
    try {
      await p.clear()
      cursor = undefined
      text.set("")
    } catch (err) {
      p.fail(err)
    } finally {
      clearing.set(false)
      void refresh(true)
    }
  }
  const copy = async () => {
    try {
      const result = await Clipboard.writeText(text())
      if (result === "failed") notify("clipboardError", undefined, true)
      else notify("copied")
    } catch (err) {
      p.fail(err)
    }
  }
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
          when={!!text()}
          else={<Empty label={t(!loaded() ? "loading" : exists() ? "emptyLog" : "missingLog")} />}
        >
          <Editor
            ref={editor}
            testID={p.editorId}
            value={text()}
            readOnly
            lineNumbers
            softWrap
            search={{ query: query() }}
            accessibilityLabel={p.label}
            {...editorLook}
          />
        </If>
      </View>
      <View class={footer}>
        <IconButton name="icon_refresh" label={t("refresh")} onPress={() => void refresh(true)} />
        <Action label={t("copy")} disabled={!text()} onPress={() => void copy()} />
        <Action
          label={t("clear")}
          disabled={!exists() || !text() || clearing()}
          onPress={() => void clear()}
        />
        <Field
          placeholder={t("search")}
          value={query()}
          onChange={(v) => query.set(v)}
          onSubmit={() => editor?.run("findNext")}
        />
        <Action label="↓" disabled={!query()} onPress={() => editor?.run("findNext")} />
        <Check
          label={t("follow")}
          checked={follow()}
          onChange={(v) => {
            follow.set(v)
            if (v && text()) {
              const lines = text().split("\n")
              editor?.revealPosition(
                { line: lines.length - 1, column: lines[lines.length - 1].length },
                false,
              )
            }
          }}
        />
      </View>
      <Text
        class="select-text px-3 pb-2 text-xs text-muted-foreground"
        style={{ numberOfLines: 2 }}
      >
        {path()}
      </Text>
    </View>
  )
}
