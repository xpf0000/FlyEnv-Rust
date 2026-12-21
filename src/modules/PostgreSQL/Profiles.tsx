import { cleanup, effect, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Action, confirm, IconButton, Tip } from "../../components/UI"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { DataProfile, DocumentTarget, Operations } from "./Wire"

registerMessages("postgresqlData", {
  data: ["Data Directory", "数据文件夹"],
  activeData: ["Data directory ({major})", "数据目录（{major}）"],
  choose: ["Choose data directory", "选择数据目录"],
  reset: ["Use default directory", "使用默认目录"],
  initialize: ["Initialize", "初始化"],
  create: ["Initialize the selected PostgreSQL data directory?", "初始化已选择的 PostgreSQL 数据目录？"],
  initialized: ["Data directory is ready", "数据目录已就绪"],
  customRoot: ["Choose an empty folder or a trusted private PostgreSQL cluster of the same major version with the root database role. Starting it can modify its data.", "请选择空目录或可信的同主版本 PostgreSQL 私有数据目录（须有 root 数据库角色）。启动会修改其中的数据。"],
  socket: ["Unix socket directory", "Unix 套接字目录"],
})

const text = (key: string, variables?: Record<string, string>) => t("postgresqlData." + key, variables)

export function Profiles(p: {
  client: ModuleClient<Installation, Operations>
  active: boolean
  details: boolean
  showDetails(): void
  bin: string
  running: boolean
  disabled: boolean
  busy: boolean
  setBusy(value: boolean): void
  afterChange(): void
}) {
  const profile = signal<{ data: DataProfile; target: DocumentTarget } | undefined>(undefined)
  const error = signal("")
  const initialized = signal("")
  let mounted = true
  let generation = 0
  cleanup(() => { mounted = false })
  const reload = async (bin: string) => {
    const turn = ++generation
    error.set("")
    profile.set(undefined)
    if (!bin) return
    try {
      const [data, target] = await Promise.all([
        p.client.specific("dataProfile", { bin }),
        p.client.specific("documentTarget", { bin }),
      ])
      if (mounted && generation === turn) profile.set({ data, target })
    } catch (cause) {
      if (mounted && generation === turn) error.set(String(cause))
    }
  }
  effect(() => { void reload(p.bin) })
  const blocked = () => p.busy || p.running || p.disabled
  const locked = () => blocked() || !profile()
  const open = async () => {
    const bin = p.bin
    error.set("")
    try {
      await FlyEnv.openServiceDataDirectory("postgresql", bin)
    } catch (cause) {
      if (mounted && bin === p.bin) fail(cause)
    }
  }
  const submit = async (action: "choose" | "reset" | "initialize") => {
    const bin = p.bin, source = profile()
    if (!bin || blocked() || (!source && action !== "reset")) return
    p.setBusy(true)
    error.set("")
    initialized.set("")
    try {
      if (action === "initialize") {
        if (!source || !await confirm(text("initialize"), text("create"))) return
        await p.client.specific("initialize", {bin, target: source.target.kind})
        if (mounted) initialized.set(bin)
      } else if (action === "choose") {
        if (!await confirm(text("choose"), text("customRoot"))) return
        if (!await FlyEnv.chooseServiceDataDirectory("postgresql", bin)) return
      } else {
        await p.client.specific("setDataProfile", {bin, target: source?.target.kind})
      }
      p.afterChange()
      if (mounted) await reload(p.bin)
    } catch (cause) {
      if (mounted) fail(cause)
    } finally {
      p.setBusy(false)
    }
  }
  if (!p.details) return <View class="flex-1 min-w-0 flex-row items-center gap-1 pl-2 pr-2">
    <Button class="shrink-0 focus-visible:outline" testID="postgresql-profile" accessibilityLabel={text("data")}
      disabled={!p.bin || p.busy} onPress={p.showDetails}>
      <Text class="text-sm text-foreground">{text("data") + ":"}</Text>
    </Button>
    <If when={!!profile()} else={
      <Text class="min-w-0 shrink text-sm text-muted-foreground" style={{numberOfLines: 1}}>
        {error() || t(p.bin ? "loading" : "notSelected")}
      </Text>
    }>
      <Button class="group min-w-0 shrink" testID="postgresql-open-directory"
        tooltip={<Tip text={profile()?.data.directory ?? ""} />} accessibilityLabel={profile()?.data.directory ?? ""}
        onPress={() => void open()}>
        <Text testID="postgresql-data-directory" class="text-sm text-foreground group-hover:text-warning"
          style={{numberOfLines: 1, textOverflow: "ellipsis"}}>
          {profile()?.data.directory}
        </Text>
      </Button>
    </If>
    <IconButton name="Edit" size={14} toolWidth={20} id="postgresql-change-dir" label={text("choose")}
      disabled={locked()} onPress={() => void submit("choose")} />
  </View>
  return <If when={!!p.bin}>
    <View class="gap-2 px-2">
      <If when={!!profile()}>
        <Button class="group min-w-0" accessibilityLabel={profile()?.data.directory ?? ""}
          onPress={() => void open()}>
          <Text class="text-xs text-muted-foreground group-hover:text-warning" style={{numberOfLines: 1, textOverflow: "ellipsis-middle"}}>
            {(p.active ? text("activeData", {major: profile()!.target.major}) : text("data")) + " · " + profile()?.data.directory}
          </Text>
        </Button>
        <If when={p.active}>
          <Text testID="postgresql-socket-directory" class="select-text text-xs text-muted-foreground" style={{numberOfLines: 1}}>
            {text("socket") + " · " + profile()?.target.socketDirectory}
          </Text>
        </If>
      </If>
      <View class="flex-row flex-wrap items-center gap-2">
        <Action id="postgresql-initialize" label={text("initialize")} disabled={locked()} onPress={() => void submit("initialize")} />
        <If when={(!profile() && !!error()) || profile()?.data.directory !== profile()?.data.defaultDirectory}>
          <Action id="postgresql-default-dir" label={text("reset")} disabled={blocked()} onPress={() => void submit("reset")} />
        </If>
      </View>
      <If when={initialized() === p.bin}><Text class="text-xs text-success">{text("initialized")}</Text></If>
      <If when={!!error()}><Text class="select-text text-xs text-destructive">{error()}</Text></If>
    </View>
  </If>
}
