import { Clipboard, computed, effect, Image, List, openUrl, reduceMotion, signal, Text, untracked, View } from "nsh"
import { Button, Input, Tooltip } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { panel, Segments } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import type { InstalledController } from "../../core/Module/ModuleInstalledItem"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import ok from "../../../assets/icons/ok.svg"
import download from "../../../assets/icons/element-plus/Download.svg"
import remove from "../../../assets/icons/element-plus/Delete.svg"
import { modelColor } from "../../core/ModelSize"
import { filterModels } from "./ModelSize"
import { commandLine, createTask } from "./Task"
import type { Group, Hardware, Model, Operations } from "./Wire"

registerMessages("ollamaModels", {
  local: ["Local", "本地"], library: ["Library", "库"], size: ["Size", "大小"],
  installed: ["Installed", "是否安装"], noVersions: ["No available version", "无可用版本"],
  running: ["Please start the Ollama service first", "请先启动Ollama服务"],
  copied: ["Copied to clipboard!", "已复制到剪贴板"],
  loading: ["Getting available versions...", "可用版本获取中..."],
})

type Row = Model & { root?: boolean; parent?: string; expandable?: boolean }
const line = "flex-row h-[59px] items-center shrink-0 border-b border-border/60"
const head = "text-sm text-muted-foreground font-bold"
const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const

export function createModels(client: ModuleClient<Installation, Operations>, list: InstalledController<Installation>, current: () => boolean) {
  const task = createTask(client)
  const tab = signal("local")
  const library = () => tab() === "all"
  const local = signal<Model[]>([])
  const groups = signal<Group[]>([])
  const hardware = signal<Hardware | undefined>(undefined)
  const fetchingLocal = signal(false)
  const fetchingLibrary = signal(false)
  const search = signal("")
  const expanded = signal(new Set<string>())
  const filtered = computed(() => filterModels(groups(), search()))
  const installed = computed(() => new Set(local().map(model => model.name)))
  const loading = () => library() ? fetchingLibrary() || task.busy() : fetchingLocal()
  const refreshing = () => fetchingLocal() || (library() ? fetchingLibrary() : list.fetching())
  let generation = 0
  const readyFor = signal("")
  const target = () => {
    const service = list.service()
    return service?.state === "running" && !service.error && service.pid && service.bin ?
      {bin: service.bin, generation: service.generation, pid: service.pid} : null
  }
  const identity = computed(() => JSON.stringify(library() ? target() : [list.selected(), list.service()?.generation]))
  let localBin = ""
  let measuring = false

  async function readLocal(force = false) {
    if (!current()) return
    const bin = identity()
    const selected = library() ? target() : null
    if (!force && localBin === bin && (local().length || fetchingLocal())) return
    const id = ++generation
    localBin = bin
    local.set([])
    readyFor.set("")
    const available = library() ? !!selected : !!list.selected()
    fetchingLocal.set(available)
    if (!available) return
    try {
      const rows = await client.specific("localModels", { target: selected })
      if (current() && generation === id && bin === identity()) { local.set(rows); readyFor.set(bin) }
    } catch (error) {
      if (current() && generation === id) fail(error)
    } finally {
      if (generation === id) fetchingLocal.set(false)
    }
  }

  async function refresh() {
    if (!library()) {
      if (await list.refreshAfterChange()) await readLocal(true)
      return
    }
    if (!fetchingLocal() && readyFor() !== identity()) void readLocal()
    if (!hardware() && !measuring) {
      measuring = true
      void client.specific("hardware", {}).then(data => { if (current()) hardware.set(data) })
        .catch(() => undefined).finally(() => { measuring = false })
    }
    if (groups().length || loading()) return
    fetchingLibrary.set(true)
    try {
      const rows = await client.specific("modelLibrary", {})
      if (current()) {
        groups.set(rows)
        expanded.set(filtered().expanded)
      }
    } catch (error) { if (current()) fail(error) }
    finally { fetchingLibrary.set(false) }
  }

  const rows = computed<Row[]>(() => {
    if (!library()) return local()
    const result: Row[] = []
    const open = expanded()
    for (const group of filtered().groups) {
      result.push({ root: true, name: group.name, size: "", expandable: !!group.children.length })
      if (open.has(group.name)) result.push(...group.children.map(item => ({ ...item, parent: group.name })))
    }
    return result
  })

  function toggle(name: string) {
    const next = new Set(expanded())
    if (next.has(name)) next.delete(name)
    else next.add(name)
    expanded.set(next)
  }
  const running = () => readyFor() === identity() ? target() : null
  function request(name: string) {
    const bin = running()
    const action = installed().has(name) ? "remove" as const : "pull" as const
    return bin ? { action, target: bin, name } : undefined
  }
  function command(name: string) {
    const value = request(name)
    return value ? commandLine(value) : t("ollamaModels.running")
  }
  async function copy(name: string) {
    if (await Clipboard.writeText(command(name)) === "failed") notify("clipboardError", undefined, true)
    else notify("ollamaModels.copied")
  }
  function execute(name: string) {
    const value = request(name)
    if (!value) return notify("ollamaModels.running", undefined, true)
    task.start(value, async () => {
      ++generation
      readyFor.set("")
      local.set([])
      localBin = ""
      fetchingLocal.set(false)
      if (library()) await readLocal(true)
      else if (await list.refreshAfterChange()) await readLocal(true)
    })
  }

  function Header() {
    function change(text: string) { search.set(text); expanded.set(filtered().expanded) }
    return <View class={line}>
      <View class={"flex-row items-center flex-1 min-w-0 gap-5 " + (library() ? "pl-3" : "pl-9")}>
        <Text class={head}>{t("ollamaModels.library")}</Text>
        <If when={library()}>
          <View class="h-[26px] w-[188px] min-w-0 shrink flex-row items-center rounded border border-input">
            <Input testID="ollama-search" accessibilityLabel={t("search")} placeholder={t("search")}
              class="h-6 min-w-0 flex-1 px-2 text-sm text-foreground placeholder:text-muted-foreground"
              value={search()} onChange={e => change(e.value)} />
            <If when={!!search()}>
              <Button testID="ollama-search-clear" class="size-6 items-center justify-center"
                accessibilityLabel={t("clear")} onPress={() => change("")}><Text class="text-muted-foreground">×</Text></Button>
            </If>
          </View>
        </If>
      </View>
      <Text class={head + " w-[150px] px-3"}>{t("ollamaModels.size")}</Text>
      <If when={library()}>
        <Text class={head + " w-[120px] text-center"}>{t("ollamaModels.installed")}</Text>
        <Text class={head + " w-[120px] text-center"}>{t("action")}</Text>
      </If>
    </View>
  }

  function Entry(p: { row: Row }) {
    const name = () => p.row.name
    const has = () => installed().has(name())
    const color = () => library() && modelColor(p.row.size, hardware())
    const tone = () => color() === "success" ? "text-success border-success/50" :
      color() === "warning" ? "text-warning border-warning/50" : "text-destructive border-destructive/50"
    return <View class={line + " hover:bg-dropdown-focus"}>
      <If when={library()} else={<Text class="flex-1 min-w-0 pl-9 text-sm text-foreground" style={clip}>{name()}</Text>}>
        <View class="flex-row flex-1 min-w-0 items-center pl-3">
          <If when={p.row.expandable} else={<View class="w-6" />}>
            <Button testID={"ollama-expand-" + name()} accessibilityLabel={name()}
              class="size-5 items-center justify-center" onPress={() => toggle(name())}>
              <View class={"size-[7px] border-muted-foreground border-r " +
                (expanded().has(name()) ? "border-b rotate-45" : "border-t rotate-45")} />
            </Button>
          </If>
          <Button testID={"ollama-copy-" + name()} accessibilityLabel={name()} class="min-w-0 shrink px-3 group"
            tooltip={<Tooltip delay={600} placement="top" class="rounded bg-foreground px-3 py-1.5">
              <Text class="text-xs text-card">{command(name())}</Text>
            </Tooltip>} onPress={() => void copy(name())}>
            <Text class="text-sm text-foreground group-hover:text-warning" style={clip}>{name()}</Text>
          </Button>
        </View>
      </If>
      <View class="w-[150px] px-3 items-start">
        <Text class={color() ? "text-xs rounded border px-[5px] leading-[18px] " + tone() : "text-sm text-foreground"}>{p.row.size}</Text>
      </View>
      <If when={library()}>
        <View class="w-[120px] items-center">
          <If when={has()}><Image src={ok} class="size-[18px] tint-success" /></If>
        </View>
        <View class="w-[120px] items-center">
          <If when={!p.row.root}>
            <Button testID={"ollama-action-" + name()} class="size-8 items-center justify-center"
              accessibilityLabel={t(has() ? "uninstall" : "download") + " " + name()} onPress={() => execute(name())}>
              <Image src={has() ? remove : download} class={"size-[14px] " + (running() ? "tint-primary" : "tint-muted-foreground")} />
            </Button>
          </If>
        </View>
      </If>
    </View>
  }

  function Table() {
    return <View class="flex-1 min-h-0 pr-1.5">
      <Header />
      <If when={rows().length} else={
        <View class={"items-center justify-center " + (library() ? "flex-1" : "h-[60px]")}>
          <Text class="text-sm text-muted-foreground">{t(loading() ? "ollamaModels.loading" : library() ? "ollamaModels.noVersions" : "ollama.empty")}</Text>
        </View>
      }>
        <List each={rows()} estimatedItemSize={59} testID="ollama-rows" class="flex-1 min-h-0"
          accessibilityLabel={t("ollama.models")} keyExtractor={(row, i) => (row.parent ?? "") + "/" + row.name + "/" + i}>
          {row => <Entry row={row()} />}
        </List>
      </If>
    </View>
  }

  function Page() {
    effect(() => {
      const selected = identity()
      const all = library()
      untracked(() => {
        if (!all || selected !== localBin || !readyFor()) void readLocal()
        if (all) void refresh()
      })
    })
    const Task = task.view
    return <View class="flex-1 min-h-0">
      <View class={panel + " shadow-md"}>
        <View class="h-[59px] flex-row items-center px-3 border-b border-border shrink-0">
          <Text class="text-sm text-foreground">{t("ollama.models")}</Text>
          <Button testID="ollama-search-web" class="size-6 items-center justify-center" accessibilityLabel="Ollama"
            onPress={() => void openUrl("https://ollama.com/search").catch(fail)}>
            <Image src={icon("http")} class="size-5 tint-foreground" />
          </Button>
          <View class="ml-6">
            <Segments joined="small" onCard value={tab()} onChange={tab.set}
              items={[{value:"local",title:t("ollamaModels.local")},{value:"all",title:t("ollamaModels.library")}]} />
          </View>
          <View class="flex-1" />
          <Button testID="ollama-refresh" accessibilityLabel={t("refresh")} onPress={() => void refresh()} busy={refreshing()} disabled={loading()}
            class="size-8 items-center justify-center disabled:opacity-50">
            <Image src={icon("icon_refresh")} class={"size-6 tint-foreground " + (refreshing() && !reduceMotion() ? "animate-spin" : "")} />
          </Button>
        </View>
        <If when={library() && task.busy()} else={<Table />}><Task /></If>
      </View>
    </View>
  }

  return { Page, busy: task.busy, dispose: () => { generation++; task.dispose() } }
}
