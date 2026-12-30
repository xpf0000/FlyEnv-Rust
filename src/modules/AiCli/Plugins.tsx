import { cleanup, colorScheme, computed, Image, List, reduceMotion, signal, Text, untracked, View } from "nsh"
import { AlertDialog, Button, Input, Tooltip } from "nsh/base"
import type { Installation } from "../../bridge"
import type { Marketplace, Plugin, PluginAction } from "../../bridge/AiCliWire"
import { ModuleClient } from "../../bridge/ModuleClient"
import { button, font, panel, Segments } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations as ClaudeOperations } from "./ClaudeCode/Wire"
import type { Operations as CodexOperations } from "./Codex/Wire"
import type { createTask } from "./Task"
import { serviceText } from "./lang"
import VideoPlay from "../../../assets/icons/element-plus/VideoPlay.svg"
import VideoPause from "../../../assets/icons/element-plus/VideoPause.svg"
import Delete from "../../../assets/icons/element-plus/Delete.svg"
import Download from "../../../assets/icons/element-plus/Download.svg"
import emptyLight from "../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../assets/icons/mkcert-empty-dark.svg"

registerMessages("aiPlugins", {
  title: ["Plugins", "插件"],
  installed: ["Installed", "已安装"],
  available: ["Available", "可用"],
  enabled: ["Enabled", "已启用"],
  disabled: ["Disabled", "已禁用"],
  enable: ["Enable", "启用"],
  disable: ["Disable", "禁用"],
  uninstall: ["Uninstall", "卸载"],
  search: ["Search plugins", "搜索插件"],
  removed: ["Plugin removed", "插件已移除"],
  codexEnabled: ["Plugin installed", "插件已安装"],
  claudeCodeEnabled: ["Plugin enabled", "插件已启用"],
  pluginDisabled: ["Plugin disabled", "插件已禁用"],
  codexConfirm: ['Are you sure to remove plugin "{name}"?', '确定要移除插件 "{name}" 吗?'],
  claudeCodeConfirm: ['Are you sure to uninstall plugin "{name}"?', '确定要卸载插件 "{name}" 吗?'],
  warning: ["Warning", "温馨提示"],
  empty: ["No Data", "暂无数据"],
})

type Task = ReturnType<typeof createTask>
type Id = "codex" | "claudeCode"
const label = (key: string) => t("aiPlugins." + key)
const spin = () => reduceMotion() ? "" : " animate-spin"
const link = "group items-center justify-center rounded active:opacity-70 focus-visible:outline disabled:opacity-40"
const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const

export function createPlugins(id: Id, current: () => boolean, task: Task) {
  const client = new ModuleClient<Installation, CodexOperations>(id)
  const claude = id === "claudeCode" ? new ModuleClient<Installation, ClaudeOperations>(id) : undefined
  const tab = signal("installed")
  const rows = signal<Plugin[]>([])
  const markets = signal<Marketplace[]>([])
  const loading = signal(false)
  const writing = signal(false)
  const inUse = () => loading() || writing()
  let disposed = false
  let version = 0
  const active = () => !disposed && current()
  const failed = () => notify("operationFailed", undefined, true)

  let refreshAfterInstall = false
  async function refresh() {
    if (!active() || inUse()) return
    loading.set(true)
    const ticket = ++version
    const list = client.specific("listPlugins", {})
    // ClaudeCode/setup.ts loads markets alongside plugins, even though this
    // page shows only the catalog's marketplace tags.
    if (claude) {
      void claude.specific("listMarketplaces", {}).then(items => {
        if (ticket === version && active()) markets.set(items)
      }).catch(() => { if (ticket === version && active()) failed() })
    }
    try {
      const items = await list
      if (active()) rows.set(items)
    } catch {
      if (active()) failed()
    } finally {
      if (active()) loading.set(false)
      if (refreshAfterInstall) {
        refreshAfterInstall = false
        void refresh()
      }
    }
  }
  async function change(pluginId: string, action: PluginAction) {
    if (!active() || task.active() || inUse()) return
    writing.set(true)
    try {
      if (!await client.specific("changePlugin", { pluginId, action })) throw new Error()
      if (!active()) return
      notify("aiPlugins." + (action === "enable" ? id + "Enabled" : action === "disable" ? "pluginDisabled" : "removed"))
    } catch {
      if (active()) failed()
      return
    } finally {
      if (active()) writing.set(false)
    }
    await refresh()
  }
  function install(pluginId: string) {
    if (!active() || inUse()) return
    task.start(size => client.specific("installPlugin", {
      pluginId, terminal: { ...size, confirmed: !size.resumeOnly },
    }), () => {
      tab.set("installed")
      if (loading()) refreshAfterInstall = true
      else void refresh()
    })
  }
  const model = { id, task, tab, rows, loading, inUse, change, install, refresh }
  return { page: () => <Plugins model={model} />, inUse, dispose() { disposed = true } }
}

function Hint(p: { text: string }) {
  return <Tooltip placement="top" delay={300} class="max-w-[480px] rounded-md border border-border bg-popover px-2 py-1">
    <Text class="text-xs text-popover-foreground">{p.text}</Text>
  </Tooltip>
}

function Tag(p: { text: string; enabled?: boolean }) {
  return <View class={"ml-2 h-5 justify-center border rounded px-[7px] " +
    (p.enabled === undefined ? "border-disabled/20 bg-disabled/10" :
      p.enabled ? "border-success/20 bg-success/10" : "border-warning/20 bg-warning/10")}>
    <Text class={"text-xs " + (p.enabled === undefined ? "text-disabled" : p.enabled ? "text-success" : "text-warning")}>
      {p.text}
    </Text>
  </View>
}

type Model = {
  id: Id
  task: Task
  tab: { (): string; set(value: string): void }
  rows(): Plugin[]
  loading(): boolean
  inUse(): boolean
  change(id: string, action: PluginAction): Promise<void>
  install(id: string): void
  refresh(): Promise<void>
}

function Row(p: { item: Plugin; model: Model; uninstall(id: string): void }) {
  const action = (key: PluginAction | "install", image: typeof Download, tint: string) => {
    const title = () => key === "install" ? t("install") : label(key)
    return <Button testID={"ai-plugin-" + key + "-" + encodeURIComponent(p.item.pluginId)}
      class={link + " size-5"} disabled={p.model.inUse()} tooltip={<Hint text={title()} />}
      accessibilityLabel={title() + " · " + p.item.name} onPress={() => {
        if (key === "install") p.model.install(p.item.pluginId)
        else if (key === "uninstall") p.uninstall(p.item.pluginId)
        else void p.model.change(p.item.pluginId, key)
      }}>
      <Image src={image} class={"size-3.5 group-hover:opacity-80 " + tint} />
    </Button>
  }
  return <View class="flex-row items-center justify-between py-3 px-2 gap-4 border-b border-border/60">
    <View class="flex-1 min-w-0 overflow-hidden">
      <View class="flex-row items-center h-[25px]">
        <Text class="text-sm font-medium text-foreground shrink" style={clip}>{p.item.name}</Text>
        <If when={!!p.item.marketplaceName}><Tag text={p.item.marketplaceName} /></If>
        <If when={p.item.installed}><Tag text={label(p.item.enabled ? "enabled" : "disabled")} enabled={p.item.enabled} /></If>
        <If when={!!p.item.installCount}>
          <Text class="ml-2 text-xs text-muted-foreground">{p.item.installCount}</Text>
        </If>
      </View>
      <If when={!!p.item.description}>
        <View class="mt-1" tooltip={<Hint text={p.item.description} />}>
          <Text class="text-xs leading-[20px] text-muted-foreground" style={clip}>{p.item.description}</Text>
        </View>
      </If>
    </View>
    <View class="flex-row shrink-0 gap-3">
      <If when={p.item.installed} else={action("install", Download, "tint-primary")}>
        <If when={p.item.enabled} else={action("enable", VideoPlay, "tint-success")}>
          {action("disable", VideoPause, "tint-dialog-foreground group-hover:tint-primary")}
        </If>
        {action("uninstall", Delete, "tint-destructive")}
      </If>
    </View>
  </View>
}

function Plugins(p: { model: Model }) {
  const model = p.model
  const task = model.task
  const search = signal("")
  const filtered = computed(() => {
    const keyword = search().toLowerCase()
    const installed = model.tab() === "installed"
    return model.rows().filter(item => item.installed === installed && (!keyword ||
      [item.name, item.description, item.marketplaceName].some(value => value.toLowerCase().includes(keyword))))
  })
  let mounted = true
  cleanup(() => { mounted = false })
  async function uninstall(name: string) {
    if (!mounted || model.inUse()) return
    const result = await AlertDialog.show({
      title: label("warning"), description: t("aiPlugins." + model.id + "Confirm", { name }),
      actions: [
        { id: "cancel", label: t("cancel"), role: "cancel" },
        { id: "accept", label: serviceText("base.confirm"), role: "default" },
      ],
    })
    if (mounted && result.action === "accept") await model.change(name, "uninstall")
  }
  untracked(() => { void model.refresh() })
  return <View testID="ai-plugins" class={panel + " shadow-md"}>
    <View class="shrink-0 flex-row items-center justify-between px-3 py-3.5 border-b border-border">
      <View class="flex-row items-center">
        <Text class={font}>{label("title")}</Text>
        <View class="ml-4">
          <Segments id="ai-plugin-tabs" joined="small" onCard value={model.tab()}
            items={["installed", "available"].map(value => ({ value, title: label(value) }))}
            onChange={value => model.tab.set(value)} />
        </View>
      </View>
      <Button testID="ai-plugin-refresh" class={link + " size-[30px]"} accessibilityLabel={t("refresh")} busy={model.loading()}
        disabled={model.inUse() || (model.id === "claudeCode" && task.active())} onPress={() => void model.refresh()}>
        <Image src={icon("icon_refresh")}
          class={"size-6 tint-dialog-foreground group-hover:tint-primary" + (model.loading() ? spin() : "")} />
      </Button>
    </View>
    <View class="flex-1 min-w-0 min-h-0 overflow-hidden p-5">
      <If when={task.active()} else={
        <View class="flex-1 min-h-0 min-w-0 overflow-hidden">
          <View class="group flex-row items-center rounded h-8 mb-3 shrink-0 border border-form-border pr-1 focus-within:border-primary">
            <Input testID="ai-plugin-search" value={search()} accessibilityLabel={label("search")} placeholder={label("search")}
              class="flex-1 h-full pl-[10px] text-sm text-foreground placeholder:text-disabled"
              onChange={({ value }) => search.set(value)} autoCorrect={false} autoCapitalize="none" />
            <If when={!!search()}>
              <Button testID="ai-plugin-clear" class={button + " size-5 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"}
                accessibilityLabel={t("clear")} onPress={() => search.set("")}>
                <Image src={icon("close")} class="size-3 tint-muted-foreground" />
              </Button>
            </If>
          </View>
          <View class="flex-1 min-h-0 overflow-hidden">
            <If when={filtered().length} else={
              <If when={!model.loading()}>
                <View testID="ai-plugin-empty" class="py-10 items-center gap-5">
                  <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
                  <Text class="text-sm text-muted-foreground">{label("empty")}</Text>
                </View>
              </If>
            }>
              <List testID="ai-plugin-list" class="flex-1 min-h-0" each={filtered()} estimatedItemSize={74}
                keyExtractor={entry => entry.pluginId} accessibilityLabel={label("title")}>
                {entry => <Row item={entry()} model={model} uninstall={id => void uninstall(id)} />}
              </List>
            </If>
            <If when={model.loading()}>
              <View testID="ai-plugin-loading" class="absolute inset-0 justify-center items-center bg-card/80"
                accessibilityState={{ busy: true }}>
                <Image src={icon("Loading")} class={"size-10 tint-primary" + spin()} accessibilityLabel={t("loading")} />
              </View>
            </If>
          </View>
        </View>
      }>
        {task.terminal()}
      </If>
    </View>
    <If when={task.active()}>
      <View class="shrink-0 flex-row py-[18px] px-5 border-t border-border">
        <If when={task.finished()} else={
          <Button testID="ai-cancel" class={button + " h-8 px-[15px] rounded border border-form-border bg-card"} onPress={task.cancel}>
            <Text class="text-sm font-medium text-dialog-foreground">{t("cancel")}</Text>
          </Button>
        }>
          <Button testID="ai-confirm" class={button + " h-8 px-[15px] rounded border border-primary bg-primary hover:bg-primary-hover"}
            onPress={task.confirm}><Text class="text-sm font-medium text-primary-foreground">{serviceText("base.confirm")}</Text></Button>
        </If>
      </View>
    </If>
  </View>
}
