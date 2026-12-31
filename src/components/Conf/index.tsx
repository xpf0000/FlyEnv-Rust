import { DocumentColors, lineNumbers } from "../Log/DocumentColors"
import { CardAppearance } from "../UI/ModuleCard"
import { EditorFindPanel } from "../UI/EditorFindPanel"
import { FileSearchRefresh } from "../UI/FileSearchRefresh"
import { configColors, configSyntax } from "./Highlight"
import { ConfigurationOverview, visibleRows, type OverviewScroll } from "./Overview"
import { editorConfig } from "../../store/Preferences"
import { visibleIni } from "../Log/VisibleIni"
import { logDecorations } from "../Log/Ini"
import { editorFamily, editorSize } from "../../store/Editor"
import { cleanup, colorScheme, computed, effect, keymap, openUrl, platform, signal, View, type JSX } from "nsh"
import { Editor, Tab, Tabs, type EditorFoldRange, type EditorRef } from "nsh/base"
import { fail as defaultFailure, notify } from "../../core/Notification"
import { t } from "../../lang/index"
import {
  Action,
  Empty,
  editorLook,
  monacoEditorLook,
  Field,
  Glyph,
  Tip,
  IconButton,
} from "../UI/index"
import type { DocumentController } from "../../core/Module/DocumentController"

export function Configuration(p: {
  document: DocumentController
  tools: {
    hint?(action: string): string
    reveal(): Promise<void>
    importFile(): Promise<string | null>
    exportFile(name: string, text: string): Promise<boolean>
    defaults(): Promise<string | null>
    defaultAvailable?(): Promise<boolean>
    compareWithImported?: boolean
    reloadDefault?(): Promise<string | null>
    readMode(): Promise<boolean>
    setMode(common: boolean): Promise<boolean>
  }
  fileOnly?: boolean
  onExported?(): void
  onError?(error: unknown): void
  userFile?: { reloadNeeded(): boolean }
  drawer?: boolean
  inSheet?: boolean
  editorId: string
  header?: JSX.Element
  toolbar?: (fileTools: JSX.Element) => JSX.Element
  monacoLayout?: boolean
  fileCard?: boolean
  reloadNeeded?: () => boolean
  missingFile?: string
  language?: string
  documentation?: string
  commonPending?: () => boolean
  flushCommon?: () => void
  common?: (setValid: (valid: boolean) => void) => JSX.Element
  check?: { disabled(): boolean; run(): void }
}) {
  const fail = p.onError ?? defaultFailure
  const { file: config, dirty, draft, loading, saving } = p.document
  const compactTools = p.fileOnly || p.drawer
  const hasFileHeader = p.fileCard || p.userFile || !!p.header
  const fileCard = !compactTools || hasFileHeader
  const joinedTools = fileCard || p.monacoLayout
  const palette = DocumentColors()
  const paint = p.language === "yaml" ? palette.yaml : !p.language || p.language === "ini" ? palette.ini : undefined
  const look = !p.monacoLayout ? editorLook : paint
    ? { ...monacoEditorLook, classes: { ...monacoEditorLook.classes, ...lineNumbers } }
    : monacoEditorLook
  const showDefault = () => !p.fileOnly && !p.userFile
  const updatingSearch = signal(false)
  const loadFile = async () => {
    const before = draft()
    await p.document.load()
    if (!alive || !config()) return
    checkDefault()
    // The native editor does not recount an unchanged query on external edits.
    if (find() && query() && draft() !== before) {
      updatingSearch.set(true)
      setTimeout(() => { if (alive) updatingSearch.set(false) }, 0)
    }
  }
  const commonValid = signal(true)
  const canSave = () => mode() === "code" || commonValid()
  const saveFile = () => {
    if (unavailable() || !canSave()) return
    p.flushCommon?.()
    return p.document.save()
  }
  let editor!: EditorRef
  const syntax = () => paint ? "custom" : configSyntax(p.language, editorConfig().theme, colorScheme())
  const display = () => p.missingFile || p.document.missing() || draft()
  const ini = visibleIni(display, () => editor, (lines, range) =>
    paint ? paint(lines, range, editorConfig().theme)
    : p.monacoLayout && syntax() === "ini"
      ? logDecorations(lines, range, "document")
      : configColors(lines, range, syntax()))
  const scroll = signal<OverviewScroll>({
    offset: { x: 0, y: 0 },
    size: { width: 0, height: 0 },
    contentSize: { width: 0, height: 0 },
  })
  const editorWidth = signal(0)
  const folds = signal<EditorFoldRange[]>([])
  const editorHeight = signal(0)
  // NSH anchors the horizontal bar to the content end, even for a short file.
  // Fill only the unused viewport without adding editable rows or scroll range.
  const editorStyles = computed(() => {
    const rows = visibleRows(ini.lines().length, folds()).count
    const paddingBottom = Math.max(0, editorHeight() - rows * editorSize().lineHeight)
    return { content: { paddingBottom } }
  })
  const updateScroll = (value: OverviewScroll) => {
    scroll.set(value)
    void ini.update()
  }
  const find = signal(false),
    query = signal(""),
    replacement = signal(""),
    matches = signal(0),
    mode = signal("code")
  let inputEpoch = 0
  effect(() => {
    draft()
    commonValid()
    inputEpoch++
  })
  let alive = true
  let modeChanged = false
  const pending = signal(false)
  const defaultText = signal<string | null>(null)
  const defaultExists = signal(false)
  let checkId = 0
  const checkDefault = () => {
    if (!showDefault() || p.missingFile || !p.tools.defaultAvailable) return
    const id = ++checkId
    void p.tools.defaultAvailable().then(value => {
      if (alive && id === checkId) defaultExists.set(value)
    }).catch(error => {
      if (alive && id === checkId) {
        defaultExists.set(false)
        fail(error)
      }
    })
  }
  cleanup(() => {
    alive = false
  })
  if (p.common)
    void p.tools
      .readMode()
      .then((common) => {
        if (alive && !modeChanged) mode.set(common ? "common" : "code")
      })
      .catch(fail)
  if (showDefault() && !p.missingFile && !p.tools.defaultAvailable) void p.tools
    .defaults()
    .then((value) => {
      if (alive) defaultText.set(value)
    })
    .catch(fail)
  const selectMode = (value: string) => {
    p.flushCommon?.()
    modeChanged = true
    mode.set(value)
    if (p.common) void p.tools.setMode(value === "common").catch(fail)
  }
  const unavailable = () => !config() || loading() || saving() || pending() || !!p.commonPending?.()
  const loadDraft = async (read: () => Promise<string | null>) => {
    if (unavailable()) return
    p.flushCommon?.()
    const session = p.document.editSession()
    const epoch = inputEpoch
    pending.set(true)
    try {
      const text = await read()
      if (alive && text !== null && p.document.editSession() === session && inputEpoch === epoch) {
        if (p.tools.compareWithImported) p.document.replaceBaseline(text)
        else p.document.replaceDraft(text)
      }
    } catch (error) {
      fail(error)
    } finally {
      pending.set(false)
    }
  }
  const exportFile = async () => {
    if (unavailable() || !canSave()) return
    p.flushCommon?.()
    pending.set(true)
    try {
      if (await p.tools.exportFile(config()!.path.split(/[\\/]/).pop() || "config.conf", draft())) {
        if (p.onExported) p.onExported()
        else notify("saved")
      }
    } catch (error) {
      fail(error)
    } finally {
      pending.set(false)
    }
  }
  if (!p.missingFile && (!config() || ((p.drawer || p.userFile) && !dirty()))) void loadFile()
  else if (config()) checkDefault()
  const showFind = () => {
    selectMode("code")
    find.set(true)
  }
  const fileTools = () => (
    <FileSearchRefresh kind="config" mainPage={!p.drawer && !p.inSheet && !p.toolbar} search={showFind} refresh={() => {
      p.flushCommon?.()
      void loadFile()
    }} loading={loading()}
      searchDisabled={!config() || !!p.missingFile}
      refreshDisabled={!!p.missingFile || loading() || saving() || pending() || !!p.commonPending?.()} />
  )
  keymap.bind("mod+s", () => void saveFile())
  keymap.bind("mod+f", showFind)
  keymap.bind(platform.os === "macos" ? "mod+alt+f" : "mod+h", showFind)
  return (
    <View class={compactTools ? "min-h-0 flex-1" : CardAppearance().panel}>
      {p.header}
      <If
        when={!!config() || !!p.document.missing() || !!p.missingFile}
        else={
          <View class="flex-1 min-h-0 justify-center">
            <Empty
              label={t(loading() ? "loading" : "unavailable")}
              action={<Action id="config-retry" label={t("retry")} onPress={() => void loadFile()} />}
            />
          </View>
        }
      >
        <View class="flex-1 min-h-0" style={{ display: mode() === "code" ? "flex" : "none" }}>
          <View class={"flex-1 min-h-0 flex-row" + (fileCard ? " m-2" : "")}
            onLayout={({ bounds }) => {
              editorWidth.set(bounds.size.width)
              editorHeight.set(bounds.size.height)
            }}>
            <Editor
              testID={p.editorId}
              ref={value => {
                editor = value
                folds.set([])
              }}
              {...look}
              styles={editorStyles()}
              fontFamily={editorFamily()} fontSize={editorSize().fontSize} lineHeight={editorSize().lineHeight}
              value={display()}
              onChange={({ value }) => { if (config() && !p.commonPending?.()) draft.set(value) }}
              readOnly={!config() || loading() || !!p.commonPending?.()}
              language={p.language ?? "ini"}
              highlighting={syntax() === "native"} decorations={syntax() === "native" ? [] : ini.colors()}
              onLayout={() => void ini.update()} onScroll={updateScroll}
              onFoldChange={({ folds: ranges }) => folds.set(ranges)}
              softWrap={false}
              scrollBeyondLastLine={false}
              tabSize={4}
              lineNumbers
              activeLine
              search={find() && !updatingSearch() ? { query: query() } : null}
              onSearchChange={({ result }) => { if (!updatingSearch()) matches.set(result.count) }}
              onFindWithSelection={({ query: q }) => {
                showFind()
                query.set(q)
              }}
              accessibilityLabel={t("config")}
            />
            <ConfigurationOverview lines={ini.lines()} folds={folds()} firstVisible={ini.visible().start.line}
              scroll={scroll()} lineHeight={editorSize().lineHeight} fontSize={editorSize().fontSize}
              editorWidth={editorWidth()}
              scrollTo={y => editor?.setScrollOffset({ x: scroll().offset.x, y })} />
            <If when={find()}>
              <EditorFindPanel kind="config" width={editorWidth()} query={query()} matches={matches()}
                change={v => query.set(v)} previous={() => editor?.run("findPrevious")}
                next={() => editor?.run("findNext")} close={() => find.set(false)}>
                <Field
                  placeholder={t("replace")}
                  value={replacement()}
                  onChange={(v) => replacement.set(v)}
                />
                <Action
                  label={t("replace")}
                  disabled={!matches()}
                  onPress={() => editor?.replace(replacement())}
                />
                <Action
                  label={t("replaceAll")}
                  disabled={!matches()}
                  onPress={() => void editor?.replaceAll(replacement())}
                />
              </EditorFindPanel>
            </If>
          </View>
        </View>
        <If when={mode() === "common"}>
          {p.common?.((valid) => {
            inputEpoch++
            commonValid.set(valid)
          })}
        </If>
      </If>
      {p.toolbar ? p.toolbar(fileTools()) : <View class={fileCard ? "min-h-[69px] flex-row flex-wrap items-center gap-3 px-5 py-[18px] border-t " + CardAppearance().divider :
        "min-h-[60px] flex-row flex-wrap items-center gap-3 bg-form-nav px-5 py-[14px]"}>
        <If when={!!p.common}>
          <Tabs class="flex-row items-center">
            <Each of={["code", "common"]}>
              {(kind) => (
                <Tab
                  testID={"tab-" + kind()}
                  selected={mode() === kind()}
                  accessibilityLabel={t(kind())}
                  tooltip={<Tip fileTool text={p.tools.hint?.(kind()) ?? t(kind())} />}
                  onPress={() => selectMode(kind())}
                  class={
                    "h-[30px] w-[42px] " +
                    "items-center justify-center border focus-visible:ring-2 focus-visible:ring-ring " +
                    (fileCard ? (kind() === "code" ? "rounded-l " : "rounded-r border-l-0 ") : "rounded ") +
                    (mode() === kind() ? "bg-primary border-primary" : "bg-card border-border")
                  }
                >
                  <Glyph
                    name={kind() === "code" ? "Document" : "Operation"}
                    onPrimary={kind() === mode()}
                    size={16}
                  />
                </Tab>
              )}
            </Each>
          </Tabs>
        </If>
        <View class={p.fileOnly ? "flex-row gap-3" : "flex-row"}>
          <IconButton
            fileTool
            toolWidth={52}
            joined={joinedTools ? "first" : undefined}
            id="config-reveal"
            name="FolderOpened"
            label={t("configReveal")}
            hint={p.tools.hint?.("open")}
            disabled={unavailable()}
            onPress={() => void p.tools.reveal().catch(fail)}
          />
          <IconButton
            fileTool
            toolWidth={52}
            joined={joinedTools ? (showDefault() ? "middle" : "last") : undefined}
            id="config-save"
            name="Save"
            label={t("save")}
            hint={p.tools.hint?.("save")}
            disabled={unavailable() || !canSave()}
            onPress={() => void saveFile()}
            accessory={
              <If when={dirty()}>
                <View class="absolute top-1 right-1 rounded-full size-1.5 bg-destructive" style={{ pointerEvents: "none" }} />
              </If>
            }
          />
          <If when={showDefault()}>
            <IconButton
              fileTool
              toolWidth={p.drawer || fileCard ? 52 : undefined}
              joined={joinedTools ? "last" : undefined}
              id="config-default"
              name="LoadDefault"
              label={t("configDefault")}
              hint={p.tools.hint?.("loadDefault")}
              disabled={unavailable() || (p.tools.defaultAvailable ? !defaultExists() : defaultText() === null)}
              onPress={() => {
                if (p.tools.defaultAvailable) return void loadDraft(() => p.tools.defaults())
                if (p.tools.reloadDefault) return void loadDraft(() => p.tools.reloadDefault!())
                const text = defaultText()
                if (text !== null) p.document.replaceDraft(text)
              }}
            />
          </If>
        </View>
        <View class="flex-row">
          <IconButton
            fileTool
            toolWidth={52}
            joined={joinedTools ? "first" : undefined}
            id="config-import"
            name="custom"
            label={t("configImport")}
            hint={p.tools.hint?.("loadCustom")}
            disabled={unavailable()}
            onPress={() => void loadDraft(() => p.tools.importFile())}
          />
          <IconButton
            fileTool
            toolWidth={52}
            joined={joinedTools ? "last" : undefined}
            id="config-export"
            name="SaveAs"
            label={t("configExport")}
            hint={p.tools.hint?.("saveCustom")}
            disabled={unavailable() || !canSave()}
            onPress={() => void exportFile()}
          />
        </View>
        <If when={!!p.documentation}>
          <IconButton fileTool toolWidth={fileCard ? 52 : undefined}
            id="config-documentation" name="http" size={20} label={p.documentation ?? ""}
            onPress={() => { if (p.documentation) void openUrl(p.documentation).catch(fail) }} />
        </If>
        <View class="ml-auto flex-row items-center gap-3 shrink-0">
          <If when={!!p.check}>
            <IconButton
              id="config-check"
              name="select"
              label={t("check")}
              disabled={p.check?.disabled() || dirty() || unavailable()}
              onPress={() => p.check?.run()}
            />
          </If>
          {fileTools()}
        </View>
      </View>}
    </View>
  )
}
