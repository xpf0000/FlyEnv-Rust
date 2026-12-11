import { cleanup, effect, signal, Text, View } from "nsh"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Action, confirm } from "../../components/UI"
import { registerMessages, t } from "../../lang"
import type { DataProfile, DocumentTarget, Operations } from "./Wire"

registerMessages("postgresqlData", {
  data: ["Data directory", "数据目录"],
  activeData: ["Data directory ({major})", "数据目录（{major}）"],
  choose: ["Choose data directory", "选择数据目录"],
  reset: ["Use default directory", "使用默认目录"],
  initialize: ["Initialize", "初始化"],
  create: ["Initialize the selected PostgreSQL data directory?", "初始化已选择的 PostgreSQL 数据目录？"],
  initialized: ["Data directory is ready", "数据目录已就绪"],
  customRoot: ["Choose a directory inside {path}.", "请选择 {path} 下的目录。"],
  socket: ["Unix socket directory", "Unix 套接字目录"],
})

const text = (key: string, variables?: Record<string, string>) => t("postgresqlData." + key, variables)

export function Profiles(p: {
  client: ModuleClient<Installation, Operations>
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
  const locked = () => p.busy || p.running || p.disabled || !profile()
  const submit = async (action: "choose" | "reset" | "initialize") => {
    const bin = p.bin, source = profile()
    if (!bin || !source || locked()) return
    p.setBusy(true)
    error.set("")
    initialized.set("")
    try {
      if (action === "initialize") {
        if (!await confirm(text("initialize"), text("create"))) return
        await p.client.specific("initialize", {bin, target: source.target.kind})
        if (mounted) initialized.set(bin)
      } else {
        if (action === "choose" && !await confirm(text("choose"), text("customRoot", {path: source.data.customRoot}))) return
        const directory = action === "choose" ? await FlyEnv.chooseProjectDirectory() : undefined
        if (directory === null) return
        await p.client.specific("setDataProfile", {bin, directory, target: source.target.kind})
      }
      p.afterChange()
      if (mounted) await reload(p.bin)
    } catch (cause) {
      if (mounted) error.set(String(cause))
    } finally {
      p.setBusy(false)
    }
  }
  return <If when={!!p.bin}>
    <View class="flex-1 min-w-[190px] gap-2 px-2">
      <If when={!!profile()}>
        <Text testID="postgresql-data-directory" class="select-text text-xs text-muted-foreground" style={{numberOfLines: 1, textOverflow: "ellipsis-middle"}}>
          {(p.running ? text("activeData", {major: profile()!.target.major}) : text("data")) + " · " + profile()?.data.directory}
        </Text>
        <If when={p.running}>
          <Text testID="postgresql-socket-directory" class="select-text text-xs text-muted-foreground" style={{numberOfLines: 1}}>
            {text("socket") + " · " + profile()?.target.socketDirectory}
          </Text>
        </If>
      </If>
      <View class="flex-row flex-wrap items-center gap-2">
        <Action id="postgresql-initialize" label={text("initialize")} disabled={locked()} onPress={() => void submit("initialize")} />
        <Action id="postgresql-change-dir" label={text("choose")} disabled={locked()} onPress={() => void submit("choose")} />
        <If when={!!profile() && profile()?.data.directory !== profile()?.data.defaultDirectory}>
          <Action id="postgresql-default-dir" label={text("reset")} disabled={locked()} onPress={() => void submit("reset")} />
        </If>
      </View>
      <If when={initialized() === p.bin}><Text class="text-xs text-success">{text("initialized")}</Text></If>
      <If when={!!error()}><Text class="select-text text-xs text-destructive">{error()}</Text></If>
    </View>
  </If>
}
