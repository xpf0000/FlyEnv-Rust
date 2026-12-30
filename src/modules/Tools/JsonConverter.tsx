import { importSelected } from "../../bridge/SelectedFiles"
// Source: FlyEnv Tools/Json/Index.vue and store.ts, c39c72d.
import { cleanup, Image, PanResponder, Scroll, signal, Text, View, type ImageAsset } from "nsh"
import { Button, Editor, Select } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import jsonIcon from "../../../assets/icons/tools/json1.svg"
import documentIcon from "../../../assets/icons/element-plus/Document.svg"
import ascIcon from "../../../assets/icons/tools/json-sort-asc.svg"
import descIcon from "../../../assets/icons/tools/json-sort-desc.svg"
import noneIcon from "../../../assets/icons/tools/json-sort-none.svg"
import saveIcon from "../../../assets/icons/tools/json-save.svg"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { button } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { locale } from "../../lang"
import { editorFamily, editorSize } from "../../store/Editor"
import type { JsonInput, Operations } from "./Wire"
import { toolText as tr } from "./lang"

const targets = [
  ["json", "JSON"], ["json-minify", "JSON Minify"], ["php", "PHP Array"],
  ["js", "JavaScript"], ["ts", "TypeScript"], ["yaml", "YAML"], ["xml", "XML"],
  ["plist", "PList"], ["toml", "TOML"], ["goStruct", "Go Struct"], ["goBson", "Go Bson"],
  ["rustSerde", "Rust Serde"], ["Java", "Java"], ["Kotlin", "Kotlin"], ["MySQL", "MySQL"],
  ["JSDoc", "JSDoc"],
].map(([value, title]) => ({ value, title }))

const originalText = (key: "input" | "idle" | "unidentified" | "parseFailed") => ({
  input: ["//Input JSON, JavaScript Object/Array, PHP Array, URL, XML, YAML, PList. Automatic conversion to selected format", "//输入 JSON, JavaScript对象或数组, PHP Array, URL, XML, YAML, PList. 自动转换成所选格式"],
  idle: ["Input Content", "请输入内容"],
  unidentified: ["Unidentified", "未识别"],
  parseFailed: ["Parse failed", "解析失败"],
}[key][locale() === "zh-CN" ? 1 : 0])

type JsonTab = JsonInput & {
  id: string
  output: string
  detected: string
  language: string
  sequence: number
  pending: boolean
  edited: boolean
}
type FileActions = {
  importFile(): Promise<string | null>
  exportFile(name: string, text: string): Promise<boolean>
}
const fileActions: FileActions = {
  importFile: () => importSelected(() => FlyEnv.importJsonConverter()),
  exportFile: (name, text) => FlyEnv.exportJsonConverter(name, text),
}

const extensionFor = (target: string) => ({
  "json": "json", "json-minify": "json", js: "js", ts: "ts", php: "php",
  yaml: "yaml", xml: "xml", plist: "plist", toml: "toml", goStruct: "go",
  goBson: "go", rustSerde: "rs", Java: "java", Kotlin: "kt", MySQL: "sql", JSDoc: "js",
}[target] ?? "txt")

const makeTab = (id: string): JsonTab => ({
  id, text: "", target: "json", sort: "none", output: "", detected: "",
  language: "javascript", sequence: 0, pending: false, edited: false,
})

function JsonOutputEditor(p: { language: string; value: string; onChange(value: string): void }) {
  return <Editor testID="json-converter-output" accessibilityLabel={tr("jsonOutput")} language={p.language} fontFamily={editorFamily()} fontSize={editorSize().fontSize} lineHeight={editorSize().lineHeight}
    class="min-w-0 min-h-0 flex-1 rounded border border-input bg-card" value={p.value} onChange={({ value }) => p.onChange(value)} softWrap scrollBeyondLastLine={false} />
}

export function createJsonConverterTool(client: ModuleClient<Installation, Operations>, files = fileActions) {
  const tabs = signal<JsonTab[]>([makeTab("tab-1")])
  const current = signal("tab-1")
  const panelWidth = signal(0)
  const preferredWidth = signal<number | null>(null)
  const splitLoaded = signal(false)
  let dragStartWidth = 0
  let dividerRevision = 0
  const dialogBusy = signal(false)
  let nextTabNumber = 2
  const selected = () => tabs().find(tab => tab.id === current()) ?? tabs()[0]
  const update = (id: string, patch: Partial<JsonTab>) => {
    tabs.set(tabs().map(tab => tab.id === id ? { ...tab, ...patch } : tab))
  }
  const leftWidth = () => {
    const available = Math.max(0, panelWidth() - 10)
    // The enclosing Tools layout can be narrower than the main window, including at 800pt.
    const minimum = Math.min(300, available * 0.42)
    return Math.round(Math.min(available - minimum, Math.max(minimum, preferredWidth() ?? available / 2)))
  }
  const loadSplit = async () => {
    if (splitLoaded()) return
    splitLoaded.set(true)
    const revision = dividerRevision
    try {
      const split = await client.specific("jsonSplit", {})
      if (revision === dividerRevision) preferredWidth.set(split.hasSavedWidth ? split.width : null)
    } catch (error) { fail(error) }
  }
  const saveSplit = () => {
    void client.specific("jsonSplit", { width: Math.min(900, Math.max(280, leftWidth())) }).catch(fail)
  }
  const splitter = PanResponder.create({
    onMoveShouldSetPanResponder: (_, { dx }) => Math.abs(dx) > 1,
    onPanResponderGrant: () => { dragStartWidth = leftWidth(); dividerRevision++ },
    onPanResponderMove: (_, { dx }) => { preferredWidth.set(dragStartWidth + dx) },
    onPanResponderRelease: saveSplit,
    onPanResponderTerminate: saveSplit,
  })

  const convert = (tab: JsonTab) => {
    const sequence = tab.sequence + 1
    if (!tab.text.trim()) {
      update(tab.id, { sequence, pending: false, output: originalText("parseFailed"), detected: tab.edited ? "unidentified" : "" })
      return
    }
    update(tab.id, { sequence, pending: true, detected: "", output: "" })
    const request: JsonInput = { text: tab.text, target: tab.target, sort: tab.sort }
    void client.specific("convertJson", request).then(result => {
      const latest = tabs().find(item => item.id === tab.id)
      if (!latest || latest.sequence !== sequence) return
      update(tab.id, { output: result.text, detected: result.detected, language: result.language, pending: false })
    }, () => {
      const latest = tabs().find(item => item.id === tab.id)
      if (!latest || latest.sequence !== sequence) return
      update(tab.id, { output: originalText("parseFailed"), detected: "unidentified", pending: false })
    })
  }
  const setInput = (id: string, text: string) => {
    const tab = tabs().find(item => item.id === id)
    if (!tab || (tab.edited && tab.text === text)) return
    update(id, { text, edited: true, sort: "none" })
    convert({ ...tab, text, edited: true, sort: "none" })
  }
  const setOutput = (text: string) => {
    const tab = selected()
    if (text === tab.output) return
    update(tab.id, { output: text, sequence: tab.sequence + 1, pending: false })
  }
  const setTarget = (target: string) => {
    const tab = selected()
    if (tab.target === target) return
    update(tab.id, { target, sort: "none" })
    convert({ ...tab, target, sort: "none" })
  }
  const setSort = (sort: string) => {
    const tab = selected()
    update(tab.id, { sort })
    convert({ ...tab, sort })
  }
  const addTab = () => {
    const id = `tab-${nextTabNumber++}`
    tabs.set([...tabs(), makeTab(id)])
    current.set(id)
  }
  const removeTab = (id: string) => {
    if (id === "tab-1") return
    const existing = tabs()
    const index = existing.findIndex(tab => tab.id === id)
    const next = existing.filter(tab => tab.id !== id)
    tabs.set(next)
    if (current() === id) current.set(next[Math.max(0, index - 1)]?.id ?? "tab-1")
  }
  const openFile = async (isOpen: () => boolean) => {
    if (dialogBusy()) return
    const tab = selected()
    dialogBusy.set(true)
    try {
      const text = await files.importFile()
      const latest = tabs().find(item => item.id === tab.id)
      if (isOpen() && latest?.sequence === tab.sequence && text !== null) setInput(tab.id, text)
    } catch (error) { fail(error) }
    finally { dialogBusy.set(false) }
  }
  const saveFile = async () => {
    const tab = selected()
    if (dialogBusy() || tab.pending) return
    dialogBusy.set(true)
    try {
      if (await files.exportFile(`json-converter.${extensionFor(tab.target)}`, tab.output)) notify("tools.jsonSaved")
    } catch (error) { fail(error) }
    finally { dialogBusy.set(false) }
  }
  const inputText = () => selected().edited ? selected().text : originalText("input")
  const inputType = () => selected().detected === "unidentified" ? originalText("unidentified") : selected().detected || originalText("idle")

  function TabBar() {
    return <View class="h-10 shrink-0 flex-row items-center border-b border-border">
      <Scroll horizontal class="min-w-0 flex-1">
        <View class="flex-row items-center">
          <Each of={tabs()} key={tab => tab.id}>{tab => <View class="h-10 shrink-0 flex-row items-center rounded-t border border-b-0 border-border">
            <Button testID={`json-converter-tab-${tab().id}`} selected={current() === tab().id} onPress={() => current.set(tab().id)}
              class="h-full px-5 items-center justify-center"><Text class={current() === tab().id ? "text-sm text-primary" : "text-sm text-foreground"}>{tab().id}</Text></Button>
            <If when={tab().id !== "tab-1"}><Button testID={`json-converter-remove-tab-${tab().id}`} accessibilityLabel={tr("jsonCloseTab")} onPress={() => removeTab(tab().id)} class="size-6 items-center justify-center rounded hover:bg-accent"><Text class="text-sm text-foreground">×</Text></Button></If>
          </View>}</Each>
        </View>
      </Scroll>
      <Button testID="json-converter-add-tab" accessibilityLabel={tr("jsonAddTab")} onPress={addTab} class="size-5 shrink-0 border border-border rounded items-center justify-center hover:bg-accent"><Text class="text-sm text-foreground">+</Text></Button>
    </View>
  }
  function ToolButton(p: { id: string; label: string; source: ImageAsset; action: () => void; disabled?: boolean; joined?: boolean }) {
    return <Button testID={p.id} accessibilityLabel={p.label} onPress={p.action} disabled={p.disabled}
      class={button + " h-6 w-9 shrink-0 border border-border bg-card items-center justify-center" + (p.joined ? " rounded-none" : " rounded")}>
      <Image src={p.source} class="size-3.5 tint-foreground" />
    </Button>
  }
  function Page() {
    let alive = true
    cleanup(() => { alive = false })
    if (!splitLoaded()) void loadSplit()
    return <View testID="json-converter-page" class="min-w-0 min-h-0 flex-1 overflow-hidden">
      <TabBar />
      <View testID="json-converter-panels" class="min-w-0 min-h-0 flex-1 flex-row pt-3" onLayout={({ bounds }) => panelWidth.set(bounds.size.width)}>
        <View testID="json-converter-left" class="min-w-0 min-h-0 shrink-0" style={{ width: leftWidth() }}>
          <View class="h-9 shrink-0 flex-row items-start justify-between">
            <Text testID="json-converter-detected" class="min-w-0 flex-1 text-sm text-foreground" style={{ numberOfLines: 1 }}>{inputType()}</Text>
            <ToolButton id="json-converter-open" label={tr("jsonOpen")} source={documentIcon} action={() => void openFile(() => alive)} disabled={dialogBusy()} />
          </View>
          <Editor testID="json-converter-input" accessibilityLabel={tr("jsonInput")} language="javascript" fontFamily={editorFamily()} fontSize={editorSize().fontSize} lineHeight={editorSize().lineHeight}
            class="min-w-0 min-h-0 flex-1 rounded border border-input bg-card" value={inputText()} onChange={({ value }) => { if (value !== inputText()) setInput(current(), value) }} softWrap scrollBeyondLastLine={false} />
        </View>
        <View testID="json-converter-splitter" class="w-[10px] shrink-0 cursor-col-resize" {...splitter.panHandlers} />
        <View testID="json-converter-right" class="min-w-0 min-h-0 flex-1">
          <View class="h-9 shrink-0 flex-row items-start" testID="json-converter-toolbar">
            <Select testID="json-converter-target" accessibilityLabel={tr("jsonTarget")} value={selected().target} items={targets} onChange={({ value }) => { if (value) setTarget(value) }}
              searchable searchTestID="json-converter-target-search" searchAccessibilityLabel={tr("jsonTarget")} searchPlaceholder={tr("jsonTarget")}
              popupClass="rounded border border-input bg-dialog py-1 shadow-md"
              searchClass="h-8 border-b border-input px-3 text-sm text-foreground"
              itemClass="min-h-8 justify-center px-3 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary"
              class="min-w-0 flex-1 max-w-[140px]" trigger={<View class="h-6 min-w-0 flex-row items-center justify-between rounded border border-input bg-card px-2"><Text class="min-w-0 flex-1 text-xs text-foreground" style={{ numberOfLines: 1 }}>{targets.find(item => item.value === selected().target)?.title ?? selected().target}</Text><Text class="text-xs text-muted-foreground">⌄</Text></View>} />
            <View class="flex-row shrink-0">
              <ToolButton id="json-converter-sort-asc" label={tr("jsonSortAsc")} source={ascIcon} action={() => setSort("asc")} joined />
              <ToolButton id="json-converter-sort-desc" label={tr("jsonSortDesc")} source={descIcon} action={() => setSort("desc")} joined />
              <ToolButton id="json-converter-sort-none" label={tr("jsonSortNone")} source={noneIcon} action={() => setSort("none")} joined />
              <ToolButton id="json-converter-save" label={tr("jsonSave")} source={saveIcon} action={() => void saveFile()} disabled={dialogBusy() || selected().pending} joined />
            </View>
          </View>
          <If when={selected().target === "json-minify"} else={
            <JsonOutputEditor language={selected().language} value={selected().output} onChange={setOutput} />
          }>
            <JsonOutputEditor language={selected().language} value={selected().output} onChange={setOutput} />
          </If>
        </View>
      </View>
    </View>
  }
  return { id: "JsonParse", icon: jsonIcon, category: "development", label: () => tr("jsonParseTitle"), page: () => <Page /> }
}
