import { FileSearchRefresh } from "../UI/FileSearchRefresh"
import { editorFamily, editorSize } from "../../store/Editor"
import { cleanup, Clipboard, keymap, signal, Text, View, type JSX } from "nsh"
import { Editor, type EditorRef } from "nsh/base"
import type { LogChunk, LogCursor } from "../../bridge"
import { visibleIni } from "./VisibleIni"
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
  monacoLayout?: boolean
  editorId: string
  label: string
  header?: JSX.Element
  fileCard?: boolean
  missingFile?: boolean
  read(cursor?: LogCursor): Promise<LogChunk>
  reveal(): Promise<void>
  clear(cursor?: LogCursor): Promise<unknown>
  onCleared?(): void
  presentation?: "application" | "drawer"
  fail(error: unknown): void
}) {
  const look = p.monacoLayout ? {
    ...editorLook,
    classes: {
      ...editorLook.classes,
      lineNumber: "text-[#237893] dark:text-[#858585]",
      activeLineNumber: "text-[#0b216f] dark:text-[#c6c6c6]",
      activeLine: "bg-editor",
    },
  } : editorLook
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
  const drawer = p.presentation === "drawer"
  const application = p.presentation === "application"
  const fileCard = p.fileCard || !!p.header || (!drawer && !application)
  const toolWidth = drawer || fileCard ? 52 : undefined
  const follow = signal(application)
  let contentHeight = -1
  const scroll = signal({ top: 0, viewport: 0, total: 0 })
  const loaded = signal(!!p.missingFile)
  const clearing = signal(false)
  const readError = signal("")
  const available = () => loaded() && exists() && !readError() && !clearing()
  const display = () => exists() || application ? text() : t("missingLog")
  const { lines, visible, colors, update: onScroll } = visibleIni(display, () => editor)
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
      const combined = result.reset || full ? result.text : text() + result.text
      const next = application ? combined : combined.slice(-192 * 1024)
      // Catch up paged journal history without waiting one polling interval per chunk.
      if (application && result.text)
        setTimeout(() => { if (alive) void refresh() }, 0)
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
    const confirmedCursor = cursor
    clearing.set(true)
    try {
      if (!application && !(await confirm(t("clear"), t("clearLog", { path: target })))) return
      if (!alive || path() !== target) return
      generation++
      await p.clear(confirmedCursor)
      if (alive) {
        text.set("")
        if (p.onCleared) p.onCleared()
        else notify("logCleared")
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
  if (!p.missingFile) void refresh(true)
  const clock = p.missingFile ? undefined : setInterval(() => void refresh(), 850)
  cleanup(() => {
    alive = false
    if (clock !== undefined) clearInterval(clock)
  })
  return (
    <View class={drawer ? "flex-1 min-h-0" : panel} testID="log-panel">
      {p.header}
      <View class={drawer ? "min-h-0 flex-1" : "min-h-0 flex-1 p-2"}>
        <If
          when={!!readError()}
          else={
            <If
              when={loaded()}
              else={<Empty label={t("loading")} />}
            >
              <View class="flex-1 min-h-0 flex-row" onLayout={() => void onScroll()}>
                <Editor
                  ref={editor}
                  testID={p.editorId}
                  value={display()}
                  readOnly
                  lineNumbers
                  softWrap
                  decorations={colors()}
                  onScroll={({ offset, contentSize, size }) => {
                    scroll.set({ top: offset.y, viewport: size.height, total: contentSize.height })
                    if (application) {
                      const atEnd = offset.y + size.height >= contentSize.height - 1
                      if (atEnd || contentHeight === contentSize.height) follow.set(atEnd)
                      contentHeight = contentSize.height
                    }
                    void onScroll()
                  }}
                  scrollBeyondLastLine={false}
                  search={{ query: tools() ? query() : "" }}
                  onFindWithSelection={({ query: selection }) => {
                    if (!available()) return
                    query.set(selection)
                    tools.set(true)
                  }}
                  accessibilityLabel={p.label}
                  {...look}
                  fontFamily={editorFamily()} fontSize={editorSize().fontSize} lineHeight={editorSize().lineHeight}
                />
                <LogOverview wide={p.monacoLayout}
                  lines={lines()}
                  first={visible().start.line}
                  scroll={scroll()}
                  scrollTo={top => editor?.setScrollOffset({ x: 0, y: top })}
                  jump={(line, column) => editor?.revealPosition({ line, column }, true)}
                />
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
          <If when={!application}>
            <Check
              label={t("follow")}
              checked={follow()}
              onChange={(value) => {
                follow.set(value)
                if (value) end()
              }}
            />
          </If>
          <IconButton id="log-tools-close" name="close" label={t("close")}
            onPress={() => tools.set(false)} />
        </View>
      </If>
      <View class={drawer ? "h-[60px] flex-row items-center gap-3 bg-form-nav px-5" :
        "flex-row items-center gap-3 border-t border-border px-5" +
        (fileCard ? " h-[69px]" : " py-5") + (application ? " bg-background" : "")}>
        <IconButton
          toolWidth={toolWidth}
          id="log-reveal"
          name="FolderOpened"
          fileTool
          label={t("revealLog")}
          disabled={!available()}
          onPress={() => void p.reveal().catch(p.fail)}
        />
        <IconButton
          toolWidth={toolWidth}
          id="log-clear"
          name="Notebook"
          fileTool
          label={t("clear")}
          disabled={!available()}
          onPress={() => void clear()}
        />
        <If when={!application}>
          <View class="flex-1" />
          <FileSearchRefresh kind="log" search={() => tools.set(true)} refresh={() => void refresh(true)}
            searchDisabled={!available()} refreshDisabled={!available()} />
        </If>
      </View>
    </View>
  )
}
