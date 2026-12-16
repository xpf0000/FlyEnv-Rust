import { cleanup, colorScheme, computed, Image, List, reduceMotion, signal, Text, untracked, View, windowSize } from "nsh"
import { AlertDialog, Button, Dialog, Input, Tooltip } from "nsh/base"
import { button, font, panel, Segments } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { registerMessages, t } from "../../lang"
import { serviceText } from "./lang"
import { acceptsToken, createMcpState, transports, type McpState } from "./McpState"
import type { McpItem } from "./Wire"
import Show from "../../../assets/icons/element-plus/View.svg"
import Hide from "../../../assets/icons/element-plus/Hide.svg"
import emptyLight from "../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../assets/icons/mkcert-empty-dark.svg"

registerMessages("aiMcp", {
  title: ["MCP", "MCP"],
  addServer: ["Add Server", "添加服务器"],
  name: ["Name", "名称"],
  type: ["Type", "类型"],
  commandOrUrl: ["Command / URL", "命令 / URL"],
  scope: ["Scope", "范围"],
  action: ["Action", "操作"],
  token: ["Token", "令牌"],
  show: ["Show token", "显示令牌"],
  hide: ["Hide token", "隐藏令牌"],
  delete: ["Delete", "删除"],
  warning: ["Warning", "温馨提示"],
  confirm: ["Confirm the deletion?", "确认删除?"],
  empty: ["No Data", "暂无数据"],
})

const label = (key: string) => t("aiMcp." + key)
const spin = () => reduceMotion() ? "" : " animate-spin"
const link = "group items-center justify-center rounded active:opacity-70 focus-visible:outline disabled:opacity-40"
const caption = "text-sm text-dialog-foreground leading-[22px] mb-2"

function Hint(p: { text: string }) {
  return <Tooltip placement="top" delay={300} class="max-w-[480px] rounded-md border border-border bg-popover px-2 py-1">
    <Text class="text-xs text-popover-foreground">{p.text}</Text>
  </Tooltip>
}

function FormInput(p: {
  id: string; title: string; value: string; placeholder: string; secret?: boolean
  locked: boolean; change(value: string): void; compose(value: boolean): void
}) {
  const revealed = signal(false)
  return <View class="mb-[18px]">
    <Text class={caption}>{p.title}</Text>
    <View class="h-8 flex-row items-center rounded border border-form-border hover:border-disabled focus-within:border-primary bg-onboarding-card px-[10px]">
      <Input testID={"ai-mcp-" + p.id} accessibilityLabel={p.title} value={p.value} placeholder={p.placeholder}
        class="h-[30px] min-w-0 flex-1 text-sm text-dialog-foreground placeholder:text-disabled"
        autoCapitalize="none" autoCorrect={false} masked={!!p.secret && !revealed()} readonly={p.locked}
        onChange={({ value }) => p.change(value)} onCompositionChange={e => p.compose(e.composing)}
        onBlur={() => p.compose(false)} />
      <If when={p.secret && p.value.length > 0}>
        <Button testID="ai-mcp-reveal" class={link + " ml-2 size-5"} disabled={p.locked}
          accessibilityLabel={label(revealed() ? "hide" : "show")} onPress={() => revealed.set(!revealed())}>
          <Image src={revealed() ? Show : Hide} class="size-3.5 tint-muted-foreground" />
        </Button>
      </If>
    </View>
  </View>
}

function Add(p: { model: McpState; close(): void }) {
  const model = p.model
  const types = transports[model.id]
  const name = signal("")
  const type = signal(types[0])
  const command = signal("")
  const token = signal("")
  const composing = signal(false)
  const locked = model.writing
  const disabled = () => model.inUse() || composing() || !name().trim() || !command().trim()
  const dismiss = () => { if (!locked()) p.close() }
  let mounted = true
  cleanup(() => { mounted = false; token.set(""); command.set("") })
  async function submit() {
    if (disabled()) return
    const ok = await model.add({ name: name(), type: type(), commandOrUrl: command(), token: token() })
    if (ok && mounted) p.close()
  }
  return <Dialog testID="ai-mcp-dialog" accessibilityLabel={label("addServer")} animation={reduceMotion() ? "none" : "fade"}
    closeOnEscape={!locked()} closeOnBackdropPress={!locked()} onOpenChange={({ open }) => { if (!open) dismiss() }}
    class="mx-auto mb-auto rounded bg-onboarding-card p-4 shadow-lg" backdropClass="bg-black/50"
    style={{ width: 500, marginTop: windowSize().height * 0.15 }}>
    <View class="h-[40.5px] flex-row justify-between">
      <Text class="flex-1 text-lg text-foreground">{label("addServer")}</Text>
      <Button testID="ai-mcp-close" accessibilityLabel={t("close")} class={button + " -mr-1 -mt-2 size-7"}
        disabled={locked()} onPress={dismiss}><Image src={icon("close")} class="size-3 tint-disabled" /></Button>
    </View>
    <FormInput id="name" title={label("name")} placeholder="my-server" value={name()} change={name.set}
      locked={locked()} compose={composing.set} />
    <View class="mb-[18px]">
      <Text class={caption}>{label("type")}</Text>
      <View class="self-start flex-row h-8">
        <Segments id="ai-mcp-type" joined value={"mcp-" + type()}
          items={types.map(title => ({ title, value: "mcp-" + title, disabled: locked() }))}
          onChange={value => type.set(value.slice(4))} />
      </View>
    </View>
    <FormInput id="command" title={label("commandOrUrl")} value={command()} change={command.set}
      placeholder={type() === "stdio" || type() === "local" ? "npx my-mcp-server" : "https://example.com/mcp"}
      locked={locked()} compose={composing.set} />
    <If when={acceptsToken(model.id, type())}>
      <FormInput id="token" title={label("token")} placeholder="Bearer token" value={token()} secret
        change={token.set} locked={locked()} compose={composing.set} />
    </If>
    <View class="mt-4 flex-row justify-end gap-3">
      <Button testID="ai-mcp-cancel" class={button + " h-8 border border-form-border bg-onboarding-card px-[15px]"}
        disabled={locked()} onPress={dismiss}><Text class={font}>{t("cancel")}</Text></Button>
      <Button testID="ai-mcp-confirm" class={button + " h-8 px-4 bg-primary hover:bg-primary-hover"}
        disabled={disabled()} onPress={() => void submit()}>
        <Text class="text-sm text-primary-foreground">{serviceText("base.confirm")}</Text>
      </Button>
    </View>
  </Dialog>
}

type Entry = { key: string; item?: McpItem }
const heading = "text-sm text-muted-foreground font-semibold leading-[32.2px]"
function Cell(p: { field: keyof McpItem; width: string; item?: McpItem; clip: boolean }) {
  const value = () => p.item ? p.item[p.field] : label(p.field)
  return <View class={"min-w-0 justify-center px-3 " + p.width}
    tooltip={p.item && p.clip ? <Hint text={value()} /> : undefined}>
    <Text class={p.item ? font + " leading-[32.2px]" : heading}
      style={p.clip ? { numberOfLines: 1, textOverflow: "ellipsis" } : undefined}>{value()}</Text>
  </View>
}

function Row(p: { item?: McpItem; clip: boolean; busy: boolean; remove(name: string): void }) {
  return <View class="flex-row items-center min-h-[49.2px] border-b border-border/60 py-2">
    <Cell field="name" width="w-[180px] shrink-0" item={p.item} clip={p.clip} />
    <Cell field="type" width="w-[100px] shrink-0" item={p.item} clip={p.clip} />
    <Cell field="commandOrUrl" width="flex-1" item={p.item} clip />
    <Cell field="scope" width="w-[100px] shrink-0" item={p.item} clip={p.clip} />
    <View class="w-[100px] shrink-0 items-center justify-center">
      <If when={p.item} else={<Text class={heading}>{label("action")}</Text>}>
        <Button testID={"ai-mcp-delete-" + encodeURIComponent(p.item!.name)} class={link + " h-7 px-1"}
          accessibilityLabel={label("delete") + " · " + p.item!.name} disabled={p.busy}
          onPress={() => p.remove(p.item!.name)}>
          <Text class="text-sm text-error-label group-hover:opacity-80">{label("delete")}</Text>
        </Button>
      </If>
    </View>
  </View>
}

function Mcp(p: { model: McpState }) {
  const model = p.model
  const adding = signal(false)
  const entries = computed<Entry[]>(() => [{ key: "header" }, ...model.rows().map(item => ({ key: "row:" + item.name, item }))])
  // 44b363be added full-row truncation to four CLIs. Kimi and OpenCode
  // retain wrapping outside the command column.
  const clip = model.id !== "kimi" && model.id !== "openCode"
  let mounted = true
  cleanup(() => { mounted = false })
  async function remove(name: string) {
    if (!mounted || model.inUse()) return
    const result = await AlertDialog.show({
      title: label("warning"), description: label("confirm"),
      actions: [
        { id: "cancel", label: t("cancel"), role: "cancel" },
        { id: "accept", label: serviceText("base.confirm"), role: "default" },
      ],
    })
    if (mounted && result.action === "accept") await model.remove(name)
  }
  untracked(() => { void model.refresh() })
  return <View testID="ai-mcp" class={panel + " shadow-md"}>
    <View class="shrink-0 flex-row items-center justify-between px-3 py-3.5 border-b border-border">
      <View class="flex-row items-center">
        <Text class={font}>{label("title")}</Text>
        <Button testID="ai-mcp-add" class={link + " ml-3 size-5"} accessibilityLabel={label("addServer")}
          tooltip={<Hint text={label("addServer")} />} disabled={model.writing()} onPress={() => adding.set(true)}>
          <Image src={icon("Plus")} class="size-3.5 tint-dialog-foreground group-hover:tint-primary" />
        </Button>
      </View>
      <Button testID="ai-mcp-refresh" class={link + " size-[30px]"} accessibilityLabel={t("refresh")}
        disabled={model.inUse()} onPress={() => void model.refresh()}>
        <Image src={icon("icon_refresh")}
          class={"size-6 tint-dialog-foreground group-hover:tint-primary" + (model.loading() ? spin() : "")} />
      </Button>
    </View>
    <View class="flex-1 min-h-0 min-w-0 overflow-hidden">
      <View class="p-5 flex-1 min-h-0 min-w-0 overflow-hidden">
        <If when={model.rows().length} else={
          <If when={!model.loading()}>
            <View testID="ai-mcp-empty" class="py-10 items-center gap-5">
              <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
              <Text class="text-sm text-muted-foreground">{label("empty")}</Text>
            </View>
          </If>
        }>
          <List testID="ai-mcp-list" class="flex-1 min-h-0" each={entries()} estimatedItemSize={49.2}
            keyExtractor={entry => entry.key} accessibilityLabel={label("title")}>
            {entry => <Row item={entry().item} clip={clip} busy={model.inUse()} remove={name => void remove(name)} />}
          </List>
        </If>
      </View>
      <If when={model.loading()}>
        <View testID="ai-mcp-loading" class="absolute inset-0 justify-center items-center bg-card/80"
          accessibilityState={{ busy: true }}>
          <Image src={icon("Loading")} class={"size-10 tint-primary" + spin()} accessibilityLabel={t("loading")} />
        </View>
      </If>
    </View>
    <If when={adding()}><Add model={model} close={() => adding.set(false)} /></If>
  </View>
}

export function createMcp(...args: Parameters<typeof createMcpState>) {
  const model = createMcpState(...args)
  return { page: () => <Mcp model={model} />, inUse: model.inUse, dispose: model.dispose }
}
