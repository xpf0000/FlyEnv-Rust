import { createFileInfoTool } from "./FileInfo"
import { createSslTool } from "./SSLMake"
import { createSystemEnvTool } from "./SystemEnv"
import { base64FileTool } from "./Base64FileConverter"
import { Image, openUrl, platform, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX, type KeyEvent } from "nsh"
import { Button, Dialog, Input } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Action, confirm, Empty, faint, outline, row } from "../../components/UI"
import type { ModuleDefinition } from "../../core/AppModules"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import urlIcon from "../../../assets/icons/tools/url.svg"
import { createCapturerTool } from "./Capturer"
import { captureRequest } from "./CapturerClient"
import { chmodCalculatorTool } from "./ChmodCalculator"
import { gitCheatsheetTool, regexCheatsheetTool } from "./Cheatsheets"
import { createBase64Tool, createUriTool, createUrlTool } from "./Converter"
import { createImageCompressTool } from "./ImageCompress/Index"
import { createEscapeHtmlTool } from "./EscapeHTML"
import { createEncryptDecryptTextTool } from "./EncryptDecryptText"
import { createJwtTool } from "./JWT"
import { createRegexTester } from "./RegexTester/Index"
import { createRsaTool } from "./RSAKeyGenerator"
import { createHashTextTool } from "./HashText"
import { httpStatusCodesTool } from "./HttpStatusCodes"
import { createKeycodeInfoTool } from "./KeycodeInfo"
import { createJsonConverterTool } from "./JsonConverter"
import { LegacyToolsImport } from "./LegacyImport"
import { createMimeTypesTool } from "./MimeTypes"
import { createQrTool } from "./QRCodeGenerator"
import { createWifiQrTool } from "./WifiQRCodeGenerator"
import { timestampTool } from "./Timestamp"
import { createTokenGeneratorTool } from "./TokenGenerator"
import { toolText as tr } from "./lang"
import type { CustomTool, CustomTools, Operations } from "./Wire"

export function createToolsModule(): ModuleDefinition {
  const client = new ModuleClient<Installation, Operations>("tools")
  const ssl = createSslTool(client)
  const definitions = [
    createHashTextTool(client), createEncryptDecryptTextTool(client),
    ...(platform.os === "macos" ? [createRsaTool(client)] : []), timestampTool,
    createUrlTool(client), createBase64Tool(client), base64FileTool, createUriTool(client),
    createJsonConverterTool(client), ...(platform.os === "macos" ? [createSystemEnvTool(client), ssl] : []),
    createMimeTypesTool(client), createKeycodeInfoTool(), httpStatusCodesTool, gitCheatsheetTool, regexCheatsheetTool, createRegexTester(), createFileInfoTool(client),
    createEscapeHtmlTool(), chmodCalculatorTool, createTokenGeneratorTool(), createJwtTool(client),
    createQrTool(client),
    createWifiQrTool(client),
    ...(platform.os === "macos" ? [createCapturerTool()] : []), createImageCompressTool(client),
  ]
  type Tool = (typeof definitions)[number]
  const active = signal<string | undefined>(undefined)
  const search = signal("")
  const expanded = signal(true)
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

  function Card(p: { tool: AnyTool; prefix: string }) {
    const custom = (): CustomTool | undefined => "custom" in p.tool ? p.tool.custom : undefined
    return <View class={outline + " min-w-[158px] flex-1 max-w-[230px] p-2 relative"}>
      <Button testID={p.prefix + "-" + p.tool.id} onPress={() => open(p.tool.id)}
        class="min-h-20 items-center justify-center gap-2 rounded hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring">
        <Image src={p.tool.icon} class="size-[30px] tint-foreground" />
        <Text class="text-sm text-foreground" style={{ numberOfLines: 1 }}>{p.tool.label()}</Text>
      </Button>
      <If when={!!custom()}>
        <View class="absolute right-3 top-3 flex-row gap-1">
          <Button testID={p.prefix + "-favorite-" + p.tool.id} accessibilityLabel={liked(p.tool.id) ? tr("unfavorite") : tr("favorite")}
            disabled={busy()} onPress={() => like(p.tool.id)} class="size-6 items-center justify-center rounded hover:bg-accent">
            <Text class="text-sm text-foreground">{liked(p.tool.id) ? "★" : "☆"}</Text>
          </Button>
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

  function AsideGroup(p: { label: string; tools: AnyTool[]; prefix: string }) {
    return <View class="gap-1">
      <Text class={faint}>{p.label}</Text>
      <Each of={p.tools} key={tool => tool.id}>
        {item => <Button testID={p.prefix + "-" + item().id} selected={active() === item().id}
          class="min-h-8 flex-row items-center gap-2 rounded px-2 hover:bg-accent selected:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
          onPress={() => open(item().id)}>
          <Image src={item().icon} class="size-4 tint-foreground" />
          <Text class="min-w-0 flex-1 text-sm text-foreground" style={{ numberOfLines: 1 }}>{item().label()}</Text>
        </Button>}
      </Each>
    </View>
  }

  function Page() {
    const keyboardHandler = () => editor() ? undefined : selected()?.onKeyDown
    const hasAside = () => expanded() && windowSize().width >= 1000
    return <View testID="tools-page" onKeyDown={keyboardHandler()} class="min-w-0 flex-1 flex-row gap-3">
      <If when={hasAside()}>
        <Scroll class={outline + " w-52 shrink-0"}>
          <View class="gap-2 p-3">
            <Text class="py-2 text-xl font-semibold text-foreground">{tr("directory")}</Text>
            <If when={favoriteTools().length > 0}>
              <AsideGroup label={tr("favorites")} tools={favoriteTools()} prefix="tools-aside-favorite" />
            </If>
            <If when={!!custom()?.items.length}>
              <AsideGroup label={tr("custom")} prefix="tools-aside" tools={customDefinitions()} />
            </If>
            <Each of={["crypto", "converter", "web", "code", "development", "images"].filter(category => definitions.some(tool => tool.category === category))} key={category => category}>
              {category => <AsideGroup label={tr(category())} prefix="tools-aside"
                tools={definitions.filter(tool => tool.category === category())} />}
            </Each>
          </View>
        </Scroll>
      </If>
      <View class="min-w-0 flex-1 gap-3">
        <View class={row + " flex-wrap"}>
          <If when={windowSize().width >= 1000}>
            <Action id="tools-fold" label={expanded() ? t("collapse") : t("expand")} onPress={() => expanded.set(!expanded())} />
          </If>
          <Action id="tools-home" label={tr("all")} onPress={() => { active.set(undefined); search.set("") }} />
          <Action id="tools-add" label={tr("addTool")} onPress={() => editCustom()} />
          <LegacyToolsImport client={client} disabled={busy()} builtInIds={definitions.map(tool => tool.id)} onImported={result => { if (alive) custom.set(result) }} />
          <Input testID="tools-search" placeholder={tr("search")} accessibilityLabel={tr("search")}
            class="h-8 min-w-36 flex-1 rounded border border-input bg-background px-2 text-sm text-foreground"
            value={search()} onChange={({ value }) => { search.set(value); if (value) active.set(undefined) }} />
        </View>
        <If when={!!error()}>
          <View class={row}>
            <Text class="min-w-0 flex-1 text-sm text-destructive">{error()}</Text>
            <Action label={t("retry")} disabled={busy()} onPress={() => void loadAll()} />
          </View>
        </If>
        <If when={!!selected()} else={<Scroll class="min-h-0 flex-1">
          <View class="gap-3">
            <If when={featured().length > 0}>
              <Text class="text-base font-semibold text-foreground">{tr("favorites")}</Text>
              <View class={row + " flex-wrap"}>
                <Each of={featured()} key={tool => tool.id}>{item => <Card tool={item()} prefix="tools-featured" />}</Each>
              </View>
            </If>
            <Text class="text-base font-semibold text-foreground">{tr("all")}</Text>
            <View class={row + " flex-wrap"}>
              <Each of={filtered()} key={tool => tool.id}>{item => <Card tool={item()} prefix="tools-open" />}</Each>
            </View>
            <If when={!filtered().length}><Empty label={tr("noTools")} /></If>
          </View>
        </Scroll>}>
          <View class={row + " justify-between"}>
            <Text class="text-base font-semibold text-foreground">{selected()?.label()}</Text>
            <If when={active() !== "SystemEnv"}>
              <Action id="tools-favorite" label={liked(active() ?? "") ? tr("unfavorite") : tr("favorite")}
                disabled={busy() || !custom()} onPress={() => { const tool = selected(); if (tool) like(tool.id) }} />
            </If>
            <If when={active() === ssl.id}><ssl.Header /></If>
          </View>
          <Each of={allDefinitions().filter(tool => tool.id === active())} key={tool => tool.id}>
            {tool => tool().page()}
          </Each>
        </If>
      </View>
      {ssl.prompt()}
      <If when={!!editor()}><CustomDialog /></If>
    </View>
  }
  return { typeFlag: "tools", moduleType: "other", label: { en: "Tools", zh: "工具箱" }, icon: "tool",
    asideIndex: 21, isService: false, isTray: false, capabilities: [], initialize: () => custom() ? Promise.resolve(true) : loadAll(),
    prewarm: () => { if (platform.os === "macos") void captureRequest("load").catch(fail) },
    page: () => <Page />, inUse: () => busy() || ssl.running(), dispose: () => { alive = false } }
}
