import { cleanup, effect, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { confirm, IconButton, Tip } from "../../components/UI"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { DataProfile, Operations } from "./Wire"

registerMessages("postgresqlData", {
  data: ["Data Directory", "数据文件夹"],
  choose: ["Choose data directory", "选择数据目录"],
  customRoot: ["Choose an empty folder or a trusted private PostgreSQL cluster of the same major version with the root database role. Starting it can modify its data.", "请选择空目录或可信的同主版本 PostgreSQL 私有数据目录（须有 root 数据库角色）。启动会修改其中的数据。"],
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
  const profile = signal<DataProfile | undefined>(undefined)
  const error = signal("")
  let mounted = true
  let generation = 0
  cleanup(() => { mounted = false })
  const reload = async (bin: string) => {
    const turn = ++generation
    error.set("")
    profile.set(undefined)
    if (!bin) return
    try {
      const data = await p.client.specific("dataProfile", { bin })
      if (mounted && generation === turn) profile.set(data)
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
  const choose = async () => {
    const bin = p.bin
    if (!bin || locked()) return
    p.setBusy(true)
    error.set("")
    try {
      if (!await confirm(text("choose"), text("customRoot"))) return
      if (!await FlyEnv.chooseServiceDataDirectory("postgresql", bin)) return
      p.afterChange()
      if (mounted) await reload(p.bin)
    } catch (cause) {
      if (mounted) fail(cause)
    } finally {
      p.setBusy(false)
    }
  }
  return <View class="flex-1 min-w-0 flex-row items-center gap-1 pl-2 pr-2">
    <Text class="shrink-0 text-sm text-foreground">{text("data") + ":"}</Text>
    <If when={!!profile()} else={
      <Text class="min-w-0 shrink text-sm text-muted-foreground" style={{numberOfLines: 1}}>
        {error() || t(p.bin ? "loading" : "notSelected")}
      </Text>
    }>
      <Button class="group min-w-0 shrink" testID="postgresql-open-directory"
        tooltip={<Tip text={profile()?.directory ?? ""} />} accessibilityLabel={profile()?.directory ?? ""}
        onPress={() => void open()}>
        <Text testID="postgresql-data-directory" class="text-sm text-foreground group-hover:text-warning"
          style={{numberOfLines: 1, textOverflow: "ellipsis"}}>
          {profile()?.directory}
        </Text>
      </Button>
    </If>
    <IconButton name="Edit" size={14} toolWidth={20} id="postgresql-change-dir" label={text("choose")}
      disabled={locked()} onPress={() => void choose()} />
  </View>
}
