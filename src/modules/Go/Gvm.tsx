import { effect, Scroll, signal, Text, untracked, View } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { nativeTerminalChannel } from "../../components/Terminal/Provider"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { Action, confirm, Empty, Field, font, Header, IconButton, panel } from "../../components/UI"
import { PackageTaskController } from "../../components/VersionManager/brew/Controller"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { GvmAction, GvmStatus, Operations } from "./Wire"

registerMessages("gvm", {
  missing: ["Go Version Manager is missing.", "未安装 Go 版本管理器。"],
  search: ["Search Go releases", "搜索 Go 发行版"],
  current: ["Default", "默认"],
  cached: ["Cached archive", "已缓存归档"],
  setDefault: ["Set as default", "设为默认"],
  confirmChange: ["Run {operation} for {name}?", "确认对 {name} 执行{operation}？"],
})

const message = (key: string) => t("gvm." + key)
const client = new ModuleClient<Installation, Operations>("golang")

export function gvmTab(sessions: TerminalSessions, refreshInstalled: () => Promise<boolean>) {
  const local = signal<GvmStatus | null>(null)
  const available = signal<string[]>([])
  const search = signal("")
  const loading = signal(false)
  const setting = signal(false)
  const failure = signal("")
  let disposed = false
  let requested = false

  const tasks = new PackageTaskController({
    sessions,
    confirm: command => confirm("GVM", command),
    busy: () => notify("busy"),
    complete: result => {
      if (result.outcome === "openFailed") return notify("operationFailed", result.error, true)
      const detail = result.refreshErrors.length
        ? t("packageRefreshFailed", { sources: result.refreshErrors.join(", ") })
        : undefined
      notify("managerCatalog.exited", detail, result.outcome !== "succeeded", { code: result.code })
    },
  })

  const readLocal = async () => {
    try {
      const result = await client.specific("gvmStatus", {})
      if (disposed) return false
      local.set(result)
      return true
    } catch (error) {
      if (!disposed) failure.set(error instanceof Error ? error.message : String(error))
      return false
    }
  }

  const refresh = async (force = false) => {
    if (disposed || loading() || (requested && !force)) return
    requested = true
    loading.set(true)
    failure.set("")
    try {
      if (await readLocal() && local()?.root) {
        const releases = await client.specific("gvmReleases", {})
        if (!disposed) available.set(releases)
      }
    } catch (error) {
      if (!disposed) failure.set(error instanceof Error ? error.message : String(error))
    } finally {
      if (!disposed) loading.set(false)
    }
  }

  const names = () => {
    const filter = search().trim().toLowerCase()
    const status = local()
    return [...new Set([...available(), ...(status?.installed ?? []), ...(status?.cached ?? [])])]
      .filter(name => name.includes(filter))
      .sort((a, b) => b.localeCompare(a, undefined, { numeric: true }))
  }

  const setDefault = async (name: string) => {
    if (setting() || tasks.pending()) return
    setting.set(true)
    try {
      const state = await client.specific("gvmSetDefault", { name })
      if (!disposed) local.set(state)
    } catch (error) {
      if (!disposed) fail(error)
    } finally {
      if (!disposed) setting.set(false)
    }
  }

  const task = (name: string, action: GvmAction) => {
    if (setting()) return
    void tasks.runTask(action, {
      namespace: "golang",
      key: "gvm-" + action + "-" + name,
      title: () => t("gvm.confirmChange", { operation: t(action), name }),
      channel: nativeTerminalChannel,
      open: size => client.specific("gvmOpen", { name, action, confirmed: !size.resumeOnly, ...size }),
    }, [
      { name: "GVM", run: readLocal },
      { name: t("installed"), run: refreshInstalled },
    ])
  }

  const GvmView = () => {
    effect(() => untracked(() => { void refresh() }))
    return <View class={panel}>
      <Header label="GVM" right={<IconButton id="gvm-refresh" label={t("refresh")} name="icon_refresh"
        disabled={loading()} onPress={() => void refresh(true)} />}>
        <Field id="gvm-search" placeholder={message("search")} value={search()} onChange={search.set} />
      </Header>
      <If when={!!failure()}><Text class="px-4 py-2 text-sm text-destructive">{failure()}</Text></If>
      <If when={!!local()?.root} else={
        <Empty label={loading() ? t("loading") : local() ? message("missing") : t("unavailable")} />
      }>
        <If when={names().length > 0} else={<Empty label={loading() ? t("loading") : t("empty")} />}>
          <Scroll class="flex-1 min-h-0">
            <Each of={names()} key={name => name}>{name => {
              const installed = () => !!local()?.installed.includes(name())
              const active = () => local()?.defaultName === name()
              const cached = () => !installed() && local()?.cached.includes(name())
              return <View testID={"gvm-row-" + name()} class="min-h-12 flex-row flex-wrap items-center gap-3 border-b border-border px-4 py-2">
                <Text class={"flex-1 " + font}>{name()}</Text>
                <If when={cached()}>
                  <Text class="text-sm text-muted-foreground">{message("cached")}</Text>
                </If>
                <If when={active()}>
                  <Text testID={"gvm-default-" + name()} class="text-sm text-muted-foreground">{message("current")}</Text>
                </If>
                <If when={installed() && !active()}>
                  <Action id={"gvm-set-default-" + name()} label={message("setDefault")} disabled={setting()}
                    onPress={() => void setDefault(name())} />
                </If>
                <Action id={"gvm-change-" + name()} label={t(installed() ? "uninstall" : "install")} disabled={setting()}
                  onPress={() => task(name(), installed() ? "uninstall" : "install")} />
              </View>
            }}</Each>
          </Scroll>
        </If>
      </If>
    </View>
  }

  return {
    tabs: [{ id: "gvm", title: () => "GVM", page: GvmView }],
    pending: () => setting() || tasks.pending(),
    dispose: () => { disposed = true; tasks.dispose() },
  }
}
