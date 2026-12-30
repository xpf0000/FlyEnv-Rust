import { DocumentColors, lineNumbers } from "./DocumentColors"
import { CardAppearance } from "../UI/ModuleCard"
import { EditorFindPanel } from "../UI/EditorFindPanel"
import { FileSearchRefresh } from "../UI/FileSearchRefresh"
import { editorFamily, editorSize } from "../../store/Editor"
import { cleanup, keymap, signal, Text, View, type JSX } from "nsh"
import { Editor, type EditorRef } from "nsh/base"
import type { LogChunk, LogCursor } from "../../bridge"
import { visibleIni } from "./VisibleIni"
import { LogOverview } from "./Overview"
import { messageSuccess, notify } from "../../core/Notification"
import { t } from "../../lang/index"
import {
  confirm,
  Empty,
  editorLook,
  IconButton,
} from "../UI/index"

export function LogView(p: {
  monacoLayout?: boolean
  revealHint?(): string
  editorId: string
  label: string
  header?: JSX.Element
  fileCard?: boolean
  missingFile?: boolean
  read(cursor?: LogCursor): Promise<LogChunk>
  observe?(): Promise<{stamp: string; empty?: boolean}>
  reveal(): Promise<void>
  clear(cursor?: LogCursor): Promise<unknown>
  onCleared?(): void
  presentation?: "application" | "drawer" | "project" | "file"
  fail(error: unknown): void
}) {
  const paint = DocumentColors().ini
  const look = p.monacoLayout ? {
    ...editorLook,
    classes: {
      ...editorLook.classes,
      lineNumber: "text-[#237893] dark:text-[#858585]",
      activeLineNumber: "text-[#0b216f] dark:text-[#c6c6c6]",
      ...(paint ? lineNumbers : {}),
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
  const matches = signal(0)
  const editorWidth = signal(0)
  const tools = signal(false)
  const project = p.presentation === "project"
  const inlineRefresh = project || p.presentation === "file"
  const drawer = project || p.presentation === "drawer"
  const application = p.presentation === "application"
  const fileCard = p.fileCard || !!p.header || (!drawer && !application)
  const toolWidth = drawer || fileCard ? 52 : undefined
  let follow = true
  let contentHeight = -1
  const scroll = signal({ top: 0, viewport: 0, total: 0 })
  const loaded = signal(!!p.missingFile)
  const loading = signal(false)
  const clearing = signal(false)
  const readError = signal("")
  const available = () => loaded() && exists() && !readError() && !clearing()
  const display = () => exists() || application ? text() : t("missingLog")
  const { lines, visible, colors, update: onScroll } = visibleIni(display, () => editor, paint)
  // NSH does not emit SearchChange for an external value update. Reissue the
  // query after the new buffer arrives so the editor owns counting and navigation.
  const updatingSearch = signal(false)
  const setContent = (value: string) => {
    if (tools() && query() && value !== text()) {
      updatingSearch.set(true)
      setTimeout(() => { if (alive) updatingSearch.set(false) }, 0)
    }
    text.set(value)
  }
  const end = () => {
    const lines = text().split("\n")
    editor?.revealPosition(
      { line: lines.length - 1, column: lines[lines.length - 1].length },
      false,
    )
  }

  // Some readers require an interactive authorization. A failed or
  // cancelled read also consumes this event, just like a file watcher.
  let observed: string | undefined
  const refresh = async (reset = false) => {
    if (!alive) return
    if (reset) {
      loading.set(true)
      pendingReset = true
      generation++
    }
    if (inFlight || clearing()) return
    if (pendingReset) cursor = undefined
    const explicit = pendingReset
    const full = explicit || !cursor
    pendingReset = false
    const gen = generation
    inFlight = true
    loading.set(true)
    try {
      if (p.observe) {
        const change = await p.observe()
        if (!alive || gen !== generation) return
        if (!explicit && change.stamp === observed) return
        observed = change.stamp
      }
      const result = await p.read(cursor)
      if (!alive || gen !== generation) return
      cursor = result.cursor ?? undefined
      path.set(result.path)
      exists.set(result.exists)
      loaded.set(true)
      readError.set("")
      if (!result.exists) {
        setContent("")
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
        setContent(next)
        setTimeout(() => { if (alive && exists()) void onScroll() }, 0)
        if (follow)
          setTimeout(() => {
            if (alive && follow) end()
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
      else loading.set(false)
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
      const cleared = await p.clear(confirmedCursor)
      if (alive) {
        setContent("")
        if (p.onCleared) p.onCleared()
        else if (p.presentation === "file") messageSuccess("success")
        else notify("logCleared")
        pendingReset = true
        if (p.observe && cleared && typeof cleared === "object" && "cursor" in cleared) {
          // A confirmed clear already owns the new cursor. Only a known
          // subsequent write can require another interactive read.
          cursor = (cleared as LogChunk).cursor ?? undefined
          pendingReset = false
          const change = await p.observe()
          if (alive) {
            observed = change.stamp
            pendingReset = change.empty === false
          }
        }
      }
    } catch (error) {
      if (alive) p.fail(error)
    } finally {
      clearing.set(false)
      if (pendingReset) void refresh()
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
    <View class={drawer ? "flex-1 min-h-0" : CardAppearance().panel} testID="log-panel">
      {p.header}
      <View class={drawer ? "min-h-0 flex-1" : "min-h-0 flex-1 p-2"}>
        <If
          when={!!readError()}
          else={
            <If
              when={loaded()}
              else={<Empty label={t("loading")} />}
            >
              <View class="flex-1 min-h-0 flex-row" onLayout={({ bounds }) => {
                editorWidth.set(bounds.size.width)
                void onScroll()
              }}>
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
                    // Growth moves the bottom before the scheduled reveal. Only a
                    // scroll in the same buffer should pause following the tail.
                    const atEnd = offset.y + size.height >= contentSize.height - 1
                    if (atEnd || contentHeight === contentSize.height) follow = atEnd
                    contentHeight = contentSize.height
                    void onScroll()
                  }}
                  scrollBeyondLastLine={false}
                  search={tools() && !updatingSearch() ? { query: query() } : null}
                  onSearchChange={({ result }) => { if (!updatingSearch()) matches.set(result.count) }}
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
                <If when={tools() && available()}>
                  <EditorFindPanel kind="log" width={editorWidth()} query={query()} matches={matches()}
                    change={v => query.set(v)} previous={() => editor?.run("findPrevious")}
                    next={() => editor?.run("findNext")} close={() => tools.set(false)} />
                </If>
              </View>
            </If>
          }
        >
          <Text class="select-text text-destructive">{readError()}</Text>
        </If>
      </View>
      <View class={project ? "flex-row items-center gap-3 px-3 py-4" : drawer ? "h-[60px] flex-row items-center gap-3 bg-form-nav px-5" :
        "flex-row items-center gap-3 border-t px-5 " + CardAppearance().divider +
        (fileCard ? " h-[69px]" : " py-5") + (application ? " bg-background" : "")}>
        <IconButton
          toolWidth={toolWidth}
          id="log-reveal"
          name="FolderOpened"
          fileTool
          label={t("revealLog")}
          hint={p.revealHint?.()}
          disabled={!available()}
          onPress={() => void p.reveal().catch(p.fail)}
        />
        <If when={inlineRefresh}>
          <IconButton fileTool toolWidth={toolWidth} id="log-refresh" name="Refresh"
            label={t("refresh")} loading={loading()} disabled={!available()}
            onPress={() => void refresh(true)} />
        </If>
        <IconButton
          toolWidth={toolWidth}
          id="log-clear"
          name="Notebook"
          fileTool
          label={t("clear")}
          disabled={!available()}
          onPress={() => void clear()}
        />
        <If when={!application && !inlineRefresh}>
          <View class="flex-1" />
          <FileSearchRefresh kind="log" search={() => tools.set(true)} refresh={() => void refresh(true)}
            loading={loading()} searchDisabled={!available()}
            refreshDisabled={!available() && !(p.observe && readError() && !clearing())} />
        </If>
      </View>
    </View>
  )
}
