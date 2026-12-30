import { createPortTool } from "./PortKill/Index"
import { createFileInfoTool } from "./FileInfo"
import { createSslTool } from "./SSLMake"
import { createWindowsEnvironment, type PathWrite } from "./WindowsEnv/Index"
import { createSystemEnvTool } from "./SystemEnv"
import { base64FileTool } from "./Base64FileConverter"
import { Image, LayoutAnimation, openUrl, platform, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX, type KeyEvent } from "nsh"
import { Button, Dialog, Input } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Action, button, confirm, Empty, Glyph, IconButton, outline, row, Tip } from "../../components/UI"
import type { ModuleDefinition } from "../../core/AppModules"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import urlIcon from "../../../assets/icons/tools/url.svg"
import caretRight from "../../../assets/icons/element-plus/CaretRight.svg"
import { createCapturerTool } from "./Capturer"
import { captureRequest } from "./CapturerClient"
import { chmodCalculatorTool } from "./ChmodCalculator"
import { gitCheatsheetTool, regexCheatsheetTool } from "./Cheatsheets"
import { createBase64Tool, createUriTool, createUrlTool } from "./Converter"
import { createEscapeHtmlTool } from "./EscapeHTML"
import { createEncryptDecryptTextTool } from "./EncryptDecryptText"
import { createJwtTool } from "./JWT"
import { createRegexTester } from "./RegexTester/Index"
import { createRsaTool } from "./RSAKeyGenerator"
import { createHashTextTool } from "./HashText"
import { httpStatusCodesTool } from "./HttpStatusCodes"
import { createImageCompressTool } from "./ImageCompress/Index"
import { createKeycodeInfoTool } from "./KeycodeInfo"
import { createJsonConverterTool } from "./JsonConverter"
import { createMimeTypesTool } from "./MimeTypes"
import { createQrTool } from "./QRCodeGenerator"
import { createWifiQrTool } from "./WifiQRCodeGenerator"
import { timestampTool } from "./Timestamp"
import { createTokenGeneratorTool } from "./TokenGenerator"
import { toolText as tr } from "./lang"
import type { CustomTool, CustomTools, Operations } from "./Wire"

interface Providers {
  port?: ReturnType<typeof createPortTool>
  environment?: ReturnType<typeof createWindowsEnvironment>
  machinePath?: PathWrite
}
export function createToolsModule(providers: Providers = {}): ModuleDefinition {
  const client = new ModuleClient<Installation, Operations>("tools")
  const ssl = createSslTool(client)
  const port = providers.port ?? createPortTool(client)
  const environment = providers.environment ?? (platform.os === "windows" && providers.machinePath
    ? createWindowsEnvironment(client, providers.machinePath) : undefined)
  const definitions = [
    createHashTextTool(client), createEncryptDecryptTextTool(client),
    ...(platform.os === "macos" ? [createRsaTool(client)] : []), timestampTool,
    createUrlTool(client), createBase64Tool(client), base64FileTool, createUriTool(client),
    createJsonConverterTool(client), ...(environment ? [environment] :
      platform.os === "macos" ? [createSystemEnvTool(client), ssl] : []),
    createMimeTypesTool(client), createKeycodeInfoTool(), httpStatusCodesTool, gitCheatsheetTool, regexCheatsheetTool, createRegexTester(), createFileInfoTool(client), port,
    createEscapeHtmlTool(), chmodCalculatorTool, createTokenGeneratorTool(), createJwtTool(client),
    createQrTool(client),
    createWifiQrTool(client),
    ...(platform.os === "macos" ? [createCapturerTool()] : []), createImageCompressTool(client),
  ]
  type Tool = (typeof definitions)[number]
  const active = signal<string | undefined>(undefined)
  const search = signal("")
  const expanded = signal<boolean | undefined>(undefined)
  const collapsedGroups = signal<string[]>([])
  const custom = signal<CustomTools | null>(null)
  const editor = signal<CustomTool | null>(null)
  const draftLabel = signal("")
  const draftUrl = signal("")
  const editorTouched = signal(false)
  const busy = signal(false)
  const error = signal("")
  let alive = true

  const mutate = async (operation: () => Promise<CustomTools>) => {
    if (busy()) return false
    busy.set(true)
    error.set("")
    try {
      const result = await operation()
      if (alive) custom.set(result)
      return alive
    } catch (failure) {
      if (alive) {
        error.set(failure instanceof Error ? failure.message : String(failure))
        fail(failure)
      }
      return false
    } finally {
      if (alive) busy.set(false)
    }
  }
  const loadAll = () => mutate(() => client.specific("customTools", {}))
  const liked = (id: string) => custom()?.favoriteIds.includes(id) ?? false
  const like = (id: string) => {
    const current = custom()
    if (!current) return
    void mutate(async () => {
      const result = await client.specific("setFavorite", { id, revision: current.revision, liked: !liked(id) })
      return { ...current, revision: result.revision, favoriteIds: result.items }
    })
  }
  type CustomEntry = {
    id: string
    icon: string
    category: "custom"
    label: () => string
    custom: CustomTool
    page: () => JSX.Element
  }
  type AnyTool = (Tool | CustomEntry) & { onKeyDown?: (event: KeyEvent) => void }
  const customDefinitions = () => (custom()?.items ?? []).map(item => ({
    id: item.id,
    icon: urlIcon,
    category: "custom" as const,
    label: () => item.label,
    custom: item,
    page: () => <CustomPage item={item} />,
  }))
  const allDefinitions = (): AnyTool[] => [...customDefinitions(), ...definitions]
  const selected = () => allDefinitions().find(tool => tool.id === active())
  const matchesSearch = (tool: AnyTool) => {
    const key = search().trim().toLowerCase()
    const label = tool.label().toLowerCase()
    return !key || key.includes(label) || `${label} ${tool.id} ${tr(tool.category)}`.toLowerCase().includes(key)
  }
  const filtered = () => allDefinitions().filter(matchesSearch)
  const favoriteTools = () => (custom()?.favoriteIds ?? []).flatMap(id => allDefinitions().filter(tool => tool.id === id))
  const featured = () => favoriteTools().filter(matchesSearch)
  const open = (id: string) => { active.set(id); search.set("") }
  const editCustom = (item?: CustomTool) => {
    if (busy()) return
    editor.set(item ?? { id: crypto.randomUUID(), label: "", component: "" })
    draftLabel.set(item?.label ?? "")
    draftUrl.set(item?.component ?? "")
    editorTouched.set(false)
  }
  const customError = () => {
    if (!editorTouched()) return ""
    if (!draftLabel().trim()) return tr("customRequired")
    if (!draftUrl().trim()) return tr("customAddressRequired")
    return ""
  }
  const saveCustom = () => {
    const item = editor()
    if (!item || busy()) return
    editorTouched.set(true)
    if (customError()) return
    const revision = custom()?.revision
    if (!revision) return
    void mutate(async () => {
      const result = await client.specific("setCustom", {
        id: item.id,
        label: draftLabel().trim(),
        component: draftUrl().trim(),
        revision,
        delete: false,
      })
      editor.set(null)
      return result
    })
  }
  const deleteCustom = async (item: CustomTool) => {
    const revision = custom()?.revision
    if (busy() || !revision) return
    if (!await confirm(tr("customDelete"), item.label)) return
    void mutate(async () => {
      const result = await client.specific("setCustom", {
        id: item.id,
        label: item.label,
        component: item.component,
        revision,
        delete: true,
      })
      if (active() === item.id) active.set(undefined)
      editor.set(null)
      return result
    })
  }

  function CustomPage(p: { item: CustomTool }) {
    const browse = async () => {
      if (!(await openUrl(p.item.component)).opened) throw new Error(tr("customOpenFailed"))
    }
    return <View class={outline + " min-w-0 flex-1 gap-4 p-4"}>
      <Text class="text-base font-semibold text-foreground">{tr("component")}</Text>
      <Input readonly value={p.item.component}
        class="h-8 min-w-0 rounded border border-input bg-background px-2 text-sm text-foreground" />
      <View class={row}>
        <Action id="tools-custom-open" label={tr("open")} onPress={() => void browse().catch(fail)} />
        <Action id="tools-custom-edit" label={tr("editTool")} disabled={busy()} onPress={() => editCustom(p.item)} />
        <Action id="tools-custom-delete" label={tr("delete")} disabled={busy()} onPress={() => void deleteCustom(p.item)} />
      </View>
    </View>
  }

  function CustomDialog() {
    const item = editor()
    return <Dialog role="dialog" testID="tools-custom-dialog" backdropTestID="tools-custom-backdrop"
        accessibilityLabel={item?.label ? tr("editTool") : tr("addTool")}
        animation={reduceMotion() ? "none" : "fade"} closeOnBackdropPress={!busy()} closeOnEscape={!busy()}
        onOpenChange={({ open }) => { if (!open && !busy()) editor.set(null) }}
        class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg" backdropClass="bg-black/50"
        style={{ width: Math.min(600, windowSize().width - 32), marginTop: windowSize().height * 0.15 }}>
        <View class="gap-4">
          <Text class="text-lg text-foreground">{item?.label ? tr("editTool") : tr("addTool")}</Text>
          <Input testID="tools-custom-label" placeholder={tr("label")} value={draftLabel()}
            class="h-8 rounded border border-input bg-background px-2 text-sm text-foreground"
            onChange={({ value }) => draftLabel.set(value)} />
          <Input testID="tools-custom-url" placeholder={tr("component")} value={draftUrl()}
            class="h-8 rounded border border-input bg-background px-2 text-sm text-foreground"
            onChange={({ value }) => draftUrl.set(value)} />
          <If when={!!(customError() || error())}><Text class="text-sm text-destructive">{customError() || error()}</Text></If>
          <View class="flex-row justify-end gap-2">
            <Action id="tools-custom-cancel" label={t("cancel")} disabled={busy()} onPress={() => editor.set(null)} />
            <Action id="tools-custom-save" label={t("confirm")} disabled={busy()} primary onPress={saveCustom} />
          </View>
        </View>
      </Dialog>
  }

  function FavoriteButton(p: { id: string; toolId: string; card?: boolean }) {
    const isFavorite = () => liked(p.toolId)
    const label = () => tr(isFavorite() ? "unfavorite" : "favorite")
    return <Button testID={p.id} accessibilityLabel={label()} selected={isFavorite()}
      tooltip={<Tip text={label()} />} disabled={busy() || !custom()} onPress={() => like(p.toolId)}
      class={button + " size-8 shrink-0" + (p.card
        ? " absolute left-1 top-1 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"
        : "")}>
      <Glyph name={isFavorite() ? "StarFilled" : "Star"} size={isFavorite() ? 24 : 20} success={isFavorite()} />
    </Button>
  }

  function Card(p: { tool: AnyTool; prefix: string; width: number }) {
    const custom = (): CustomTool | undefined => "custom" in p.tool ? p.tool.custom : undefined
    return <View class="group relative h-[107px] min-w-0 shrink-0 bg-card hover:shadow-lg" style={{ width: p.width }}>
      <Button testID={p.prefix + "-" + p.tool.id} onPress={() => open(p.tool.id)}
        class="h-full min-w-0 items-center justify-center gap-2 px-3 focus-visible:ring-2 focus-visible:ring-ring">
        <Image src={p.tool.icon} class="size-[30px] tint-foreground" />
        <Text class="text-sm text-foreground" style={{ numberOfLines: 1 }}>{p.tool.label()}</Text>
      </Button>
      <FavoriteButton id={p.prefix + "-favorite-" + p.tool.id} toolId={p.tool.id} card />
      <If when={!!custom()}>
        <View class="absolute right-3 top-3 flex-row gap-1">
          <Button testID={p.prefix + "-edit-" + p.tool.id} accessibilityLabel={tr("editTool")}
            disabled={busy()} onPress={() => editCustom(custom())} class="size-6 items-center justify-center rounded hover:bg-accent">
            <Text class="text-xs text-foreground">✎</Text>
          </Button>
          <Button testID={p.prefix + "-delete-" + p.tool.id} accessibilityLabel={tr("delete")}
            disabled={busy()} onPress={() => void deleteCustom(custom()!)} class="size-6 items-center justify-center rounded hover:bg-accent">
            <Text class="text-xs text-foreground">×</Text>
          </Button>
        </View>
      </If>
    </View>
  }

  function AsideGroup(p: { category: string; tools: AnyTool[]; prefix: string }) {
    const isExpanded = () => !collapsedGroups().includes(p.category)
    const toggle = () => collapsedGroups.set(isExpanded()
      ? [...collapsedGroups(), p.category]
      : collapsedGroups().filter(category => category !== p.category))
    return <View>
      <View class="h-[30px] flex-row items-center">
        <Button testID={"tools-group-" + p.category} accessibilityLabel={tr(p.category)}
          expanded={isExpanded()} class={button + " h-full w-6 shrink-0"} onPress={toggle}>
          <Image src={caretRight} class={"size-3 tint-muted-foreground" + (isExpanded() ? " rotate-90" : "")} />
        </Button>
        <Text class="text-sm text-muted-foreground">{tr(p.category)}</Text>
      </View>
      <If when={isExpanded()}>
        <Each of={p.tools} key={tool => tool.id}>
          {item => <Button testID={p.prefix + "-" + item().id} selected={active() === item().id}
            class="h-[30px] flex-row items-center gap-3 pl-[42px] hover:bg-accent selected:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
            onPress={() => open(item().id)}>
            <Image src={item().icon} class="size-[15px] shrink-0 tint-foreground" />
            <Text class="min-w-0 flex-1 text-sm text-foreground" style={{ numberOfLines: 1 }}>{item().label()}</Text>
          </Button>}
        </Each>
      </If>
    </View>
  }

  function Page() {
    const keyboardHandler = () => editor() ? undefined : selected()?.onKeyDown
    const catalogWidth = signal(0)
    const columnCount = () => {
      const width = windowSize().width
      if (width >= 1536) return 5
      if (width >= 1280) return 4
      return width >= 1024 ? 3 : 2
    }
    const tileWidth = () => Math.max(0, Math.floor((catalogWidth() - 16 * (columnCount() - 1)) / columnCount()))
    const hasAside = () => expanded() ?? (windowSize().width >= 1000)
    const toggleAside = () => {
      if (!reduceMotion())
        LayoutAnimation.configureNext({ duration: 300, update: { type: "easeInEaseOut" } })
      expanded.set(!hasAside())
    }
    // Main supplies 20 pt top/bottom and 14/22 pt side insets.
    // The original Tools card starts 8 pt from the top and ends at the bottom.
    return <View testID="tools-page" onKeyDown={keyboardHandler()} class="-mt-3 -mb-5 -mr-2 min-h-0 min-w-0 flex-1 flex-row overflow-hidden rounded border border-border bg-card p-3">
      <If when={hasAside()}>
        <Scroll testID="tools-directory" class="min-h-0 w-60 shrink-0">
          <View class="px-3">
            <Text class="pb-6 pt-4 text-center text-3xl font-bold leading-9 text-tools-directory-heading">{tr("directory").toUpperCase()}</Text>
            <If when={favoriteTools().length > 0}>
              <AsideGroup category="favorites" tools={favoriteTools()} prefix="tools-aside-favorite" />
            </If>
            <If when={!!custom()?.items.length}>
              <AsideGroup category="custom" prefix="tools-aside" tools={customDefinitions()} />
            </If>
            <Each of={["code", "development", "crypto", "converter", "web", "images"].filter(category => definitions.some(tool => tool.category === category))} key={category => category}>
              {category => <AsideGroup category={category()} prefix="tools-aside"
                tools={definitions.filter(tool => tool.category === category())} />}
            </Each>
          </View>
        </Scroll>
      </If>
      <View testID="tools-workspace" class="min-h-0 min-w-0 flex-1 overflow-hidden bg-tools-workspace p-4">
        <View testID="tools-toolbar" class="shrink-0 flex-row items-center pb-4">
          <View class="shrink-0 flex-row items-center gap-2">
            <IconButton id="tools-fold" name={hasAside() ? "Fold" : "Expand"} size={24}
              label={hasAside() ? t("collapse") : t("expand")} onPress={toggleAside} />
            <IconButton id="tools-home" name="host" size={24} label={tr("all")}
              onPress={() => { active.set(undefined); search.set("") }} />
          </View>
          <Input testID="tools-search" accessibilityLabel={tr("search")}
            class="ml-4 mr-2 h-8 min-w-0 flex-1 rounded border border-input bg-card px-2 text-sm text-foreground"
            value={search()} onChange={({ value }) => { search.set(value); if (value) active.set(undefined) }} />
          <IconButton id="tools-add" name="Plus" size={24} label={tr("addTool")} onPress={() => editCustom()} />
        </View>
        <If when={!!error()}>
          <View class={row}>
            <Text class="min-w-0 flex-1 text-sm text-destructive">{error()}</Text>
            <Action label={t("retry")} disabled={busy()} onPress={() => void loadAll()} />
          </View>
        </If>
        <If when={!!selected()} else={<Scroll class="min-h-0 flex-1">
          <View testID="tools-catalog" onLayout={({ bounds }) => catalogWidth.set(bounds.size.width)}>
            <If when={featured().length > 0}>
              <Text class="py-3 text-sm text-foreground">{tr("favorites")}</Text>
              <View class="flex-row flex-wrap gap-4">
                <Each of={featured()} key={tool => tool.id}>{item => <Card tool={item()} prefix="tools-featured" width={tileWidth()} />}</Each>
              </View>
            </If>
            <Text class="py-3 text-sm text-foreground">{tr("all")}</Text>
            <View class="flex-row flex-wrap gap-4">
              <Each of={filtered()} key={tool => tool.id}>{item => <Card tool={item()} prefix="tools-open" width={tileWidth()} />}</Each>
            </View>
            <If when={!filtered().length}><Empty label={tr("noTools")} /></If>
          </View>
        </Scroll>}>
          <View testID="tools-detail-header" class="h-[55px] shrink-0 flex-row items-center gap-2">
            <Text testID="tools-detail-title" class="min-w-0 shrink text-xl text-foreground">{selected()?.label()}</Text>
            <If when={active() !== "SystemEnv"}>
              <FavoriteButton id="tools-favorite" toolId={active() ?? ""} />
            </If>
            <If when={active() === ssl.id}><ssl.Header /></If>
          </View>
          <Each of={allDefinitions().filter(tool => tool.id === active())} key={tool => tool.id}>
            {tool => tool().page()}
          </Each>
        </If>
      </View>
      {ssl.prompt()}
      {port.dialog()}
      <If when={!!editor()}><CustomDialog /></If>
    </View>
  }
  return { typeFlag: "tools", moduleType: "other", label: { en: "Tools", zh: "工具箱" }, icon: "tool",
    asideIndex: 21, isService: false, isTray: false, capabilities: [], initialize: () => custom() ? Promise.resolve(true) : loadAll(),
    prewarm: () => { if (platform.os === "macos") void captureRequest("load").catch(fail) },
    page: () => <Page />, inUse: () => busy() || ssl.running() || port.running() || !!environment?.running(), dispose: () => { alive = false; port.dispose(); environment?.dispose() } }
}
