import { FileSearchRefresh } from "../UI/FileSearchRefresh"
import { configColors, configSyntax } from "./Highlight"
import { ConfigurationOverview, visibleRows, type OverviewScroll } from "./Overview"
import { editorConfig } from "../../store/Preferences"
import { visibleIni } from "../Log/VisibleIni"
import { editorFamily, editorSize } from "../../store/Editor"
import { cleanup, colorScheme, computed, effect, keymap, openUrl, platform, signal, Text, View, type JSX } from "nsh"
import { Editor, Tab, Tabs, type EditorFoldRange, type EditorRef } from "nsh/base"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang/index"
import {
  Action,
  Empty,
  editorLook,
  faint,
  Field,
  Glyph,
  Tip,
  IconButton,
  panel,
} from "../UI/index"
import type { DocumentController } from "../../core/Module/DocumentController"

export function Configuration(p: {
  document: DocumentController
  tools: {
    reveal(): Promise<void>
    importFile(): Promise<string | null>
    exportFile(name: string, text: string): Promise<boolean>
    defaults(): Promise<string | null>
    reloadDefault?(): Promise<string | null>
    readMode(): Promise<boolean>
    setMode(common: boolean): Promise<boolean>
  }
  fileOnly?: boolean
  userFile?: { reloadNeeded(): boolean }
  drawer?: boolean
  editorId: string
  header?: JSX.Element
  fileCard?: boolean
  reloadNeeded?: () => boolean
  missingFile?: string
  language?: string
  documentation?: string
  commonPending?: () => boolean
  common?: (setValid: (valid: boolean) => void) => JSX.Element
  check?: { disabled(): boolean; run(): void }
}) {
  const { file: config, dirty, draft, loading, saving } = p.document
  const compactTools = p.fileOnly || p.drawer
  const hasFileHeader = p.fileCard || p.userFile || !!p.header
  const fileCard = !compactTools || hasFileHeader
  const showDefault = () => !p.fileOnly && !p.userFile
  const loadFile = () => p.document.load()
  const commonValid = signal(true)
  const canSave = () => mode() === "code" || commonValid()
  const saveFile = () => !unavailable() && canSave() && p.document.save()
  let editor!: EditorRef
  const syntax = () => configSyntax(p.language, editorConfig().theme, colorScheme())
  const display = () => p.missingFile || p.document.missing() || draft()
  const ini = visibleIni(display, () => editor, (lines, range) => configColors(lines, range, syntax()))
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
  if (!p.fileOnly && !p.userFile && !p.missingFile) void p.tools
    .defaults()
    .then((value) => {
      if (alive) defaultText.set(value)
    })
    .catch(fail)
  const selectMode = (value: string) => {
    modeChanged = true
    mode.set(value)
    if (p.common) void p.tools.setMode(value === "common").catch(fail)
  }
  const unavailable = () => !config() || loading() || saving() || pending() || !!p.commonPending?.()
  const loadDraft = async (read: () => Promise<string | null>) => {
    if (unavailable()) return
    const session = p.document.editSession()
    const epoch = inputEpoch
    pending.set(true)
    try {
      const text = await read()
      if (alive && text !== null && p.document.editSession() === session && inputEpoch === epoch) {
        p.document.replaceDraft(text)
      }
    } catch (error) {
      fail(error)
    } finally {
      pending.set(false)
    }
  }
  const exportFile = async () => {
    if (unavailable() || !canSave()) return
    pending.set(true)
    try {
      if (await p.tools.exportFile(config()!.path.split(/[\\/]/).pop() || "config.conf", draft()))
        notify("saved")
    } catch (error) {
      fail(error)
    } finally {
      pending.set(false)
    }
  }
  if (!p.missingFile && (!config() || ((p.drawer || p.userFile) && !dirty()))) void loadFile()
  const showFind = () => {
    selectMode("code")
    find.set(true)
  }
  keymap.bind("mod+s", () => void saveFile())
  keymap.bind("mod+f", showFind)
  keymap.bind(platform.os === "macos" ? "mod+alt+f" : "mod+h", showFind)
  return (
    <View class={compactTools ? "min-h-0 flex-1" : panel}>
      {p.header}
      <If
        when={!!config() || !!p.document.missing() || !!p.missingFile}
        else={
          <Empty
            label={t(loading() ? "loading" : "unavailable")}
            action={<Action label={t("retry")} onPress={() => void loadFile()} />}
          />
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
              {...editorLook}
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
              search={{ query: find() ? query() : "" }}
              onSearchChange={({ result }) => matches.set(result.count)}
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
              <View testID="config-find-panel" class="absolute top-0 right-0 flex-col gap-1 p-2 rounded-md border border-border bg-card shadow-md"
                style={{ width: Math.min(420, editorWidth()) }}>
                <View class="flex-row flex-wrap items-center gap-1">
                  <Field
                    id="config-find"
                    autoFocus
                    placeholder={t("search")}
                    value={query()}
                    onChange={(v) => query.set(v)}
                    onSubmit={() => editor?.run("findNext")}
                  />
                  <Action label="↑" onPress={() => editor?.run("findPrevious")} />
                  <Action label="↓" onPress={() => editor?.run("findNext")} />
                  <Text class={faint}>{t("matches", { count: matches() })}</Text>
                  <IconButton id="config-find-close" name="close" label={t("close")} onPress={() => find.set(false)} />
                </View>
                <View class="flex-row flex-wrap items-center gap-1">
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
                </View>
              </View>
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
      <View class={fileCard ? "min-h-[69px] flex-row flex-wrap items-center gap-3 px-5 py-[18px] border-t border-border" :
        "min-h-[60px] flex-row flex-wrap items-center gap-3 bg-form-nav px-5 py-[14px]"}>
        <If when={!!p.common}>
          <Tabs class="flex-row items-center">
            <Each of={["code", "common"]}>
              {(kind) => (
                <Tab
                  testID={"tab-" + kind()}
                  selected={mode() === kind()}
                  accessibilityLabel={t(kind())}
                  tooltip={<Tip fileTool text={t(kind())} />}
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
            joined={fileCard ? "first" : undefined}
            id="config-reveal"
            name="FolderOpened"
            label={t("configReveal")}
            disabled={unavailable()}
            onPress={() => void p.tools.reveal().catch(fail)}
          />
          <IconButton
            fileTool
            toolWidth={52}
            joined={fileCard ? (showDefault() ? "middle" : "last") : undefined}
            id="config-save"
            name="Save"
            label={t("save")}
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
              joined={fileCard ? "last" : undefined}
              id="config-default"
              name="LoadDefault"
              label={t("configDefault")}
              disabled={unavailable() || defaultText() === null}
              onPress={() => {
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
            joined={fileCard ? "first" : undefined}
            id="config-import"
            name="custom"
            label={t("configImport")}
            disabled={unavailable()}
            onPress={() => void loadDraft(() => p.tools.importFile())}
          />
          <IconButton
            fileTool
            toolWidth={52}
            joined={fileCard ? "last" : undefined}
            id="config-export"
            name="SaveAs"
            label={t("configExport")}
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
          <FileSearchRefresh kind="config" search={showFind} refresh={() => void loadFile()}
            searchDisabled={!config() || !!p.missingFile}
            refreshDisabled={!!p.missingFile || loading() || saving() || pending() || !!p.commonPending?.()} />
        </View>
      </View>
    </View>
  )
}
