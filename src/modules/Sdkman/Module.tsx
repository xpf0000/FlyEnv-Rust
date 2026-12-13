import { effect, List, platform, signal, Text, untracked, View } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Action, confirm, Empty, Field, font, Header, IconButton, panel } from "../../components/UI"
import { nativeTerminalChannel } from "../../components/Terminal/Provider"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { PackageTaskController } from "../../components/VersionManager/brew/Controller"
import { notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { MissingSdkman, SetupTerminal, setupTask } from "./Setup"
import { sdkCommand, Versions } from "./Versions"
import type { Action as SdkmanAction, Candidate, Catalog, Operations } from "./Wire"

const Sdkman = { typeFlag: "sdkman", capabilities: ["terminal"] } as const
const client = new ModuleClient<Installation, Operations>(Sdkman.typeFlag)

registerMessages("sdkman", {
  loading: ["Getting available versions...", "可用版本获取中..."],
  empty: ["No available version", "无可用版本"],
  missing: ["SDKMAN is missing.", "未安装 SDKMAN。"],
  search: ["Search SDKMAN versions", "搜索 SDKMAN 版本"],
  local: ["Local", "本地"],
  current: ["Current", "当前"],
})

export function createSdkmanPage(
  candidate: Candidate,
  current: () => boolean,
  sessions: TerminalSessions,
  refreshInstalled: () => Promise<boolean>,
) {
  const setup = setupTask(client, sessions)
  let setupRevision = setup.revision()
  const state = signal<Catalog | null>(null)
  const loading = signal(false)
  const search = signal("")
  const error = signal("")
  let disposed = false
  let inFlight: Promise<Catalog | null> | undefined
  const load = () => {
    if (disposed) return Promise.resolve(null)
    if (inFlight) return inFlight
    loading.set(true)
    error.set("")
    inFlight = client.specific("catalog", {candidate})
      .then(result => {
        if (disposed) return null
        state.set(result)
        return result
      })
      .catch(cause => {
        if (!disposed) error.set(cause instanceof Error ? cause.message : String(cause))
        return null
      })
      .finally(() => {
        inFlight = undefined
        if (!disposed) loading.set(false)
      })
    return inFlight
  }
  const tasks = new PackageTaskController({
    sessions,
    confirm: command => confirm("SDKMAN", t("managerCatalog.confirm", {command})),
    busy: () => notify("busy"),
    complete: result => {
      if (result.outcome === "openFailed") return notify("operationFailed", result.error, true)
      const detail = result.refreshErrors.length
        ? t("packageRefreshFailed", {sources: result.refreshErrors.join(", ")})
        : undefined
      notify(result.outcome === "canceled" ? "terminalCanceled" : "managerCatalog.exited", detail,
        result.outcome === "failed" || !!detail, {code: result.code})
    },
  })
  const change = (identifier: string, action: SdkmanAction) => {
    if (setup.pending()) return
    void tasks.runTask(action, {
      namespace: Sdkman.typeFlag,
      key: [candidate, action, identifier].join("-"),
      title: () => sdkCommand(candidate, action, identifier),
      channel: nativeTerminalChannel,
      open: size => client.specific("open", {candidate, identifier, action, confirmed: !size.resumeOnly, ...size}),
    }, [
      { name: "SDKMAN", run: async succeeded => {
        // A catalog read that started before the command exited is stale.
        if (inFlight) await inFlight
        const next = await load()
        return !!next?.available && (!succeeded ||
          next.entries.some(row => row.identifier === identifier && row.installed) === (action === "install"))
      } },
      { name: t("installed"), run: refreshInstalled },
    ])
  }
  const missing = () => state()?.available === false && !error() && !loading()
  const missingView = () => platform.os === "macos" ?
    <MissingSdkman task={setup} /> : <Empty label={t("sdkman.missing")} />
  function page() {
    effect(() => {
      const revision = setup.revision()
      untracked(() => {
        if (!current()) return
        const changed = setupRevision !== revision
        setupRevision = revision
        if (changed && inFlight) void inFlight.then(load)
        else if (changed || !state()) void load()
      })
    })
    if (candidate !== "java") {
      return <If when={setup.visible()} else={
        <If when={missing()} else={
          <Versions candidate={candidate} entries={state()?.entries ?? []} loading={loading()}
            error={error()} busy={tasks.pending() || setup.pending()} change={change} />}>
          {missingView()}
        </If>
      }>
        <SetupTerminal task={setup} />
      </If>
    }
    const prefix = "sdkman-" + candidate
    const rows = () => {
      const query = search().trim().toLowerCase()
      return state()?.entries.filter(row =>
        [row.identifier, row.version, row.vendor ?? ""].some(field => field.toLowerCase().includes(query))
      ) ?? []
    }
    return <View class={panel}>
      <Header label="SDKMAN" right={<IconButton id={prefix + "-refresh"} label={t("refresh")}
        name="icon_refresh" disabled={loading() || tasks.pending() || setup.pending()} onPress={() => void load()} />}>
        <Field id={prefix + "-search"} placeholder={t("sdkman.search")} value={search()} onChange={search.set} />
      </Header>
      <If when={setup.visible()}><SetupTerminal task={setup} /></If>
      <If when={!setup.visible()}>
      <If when={!!error()}><Text class="px-4 py-2 text-sm text-destructive">{error()}</Text></If>
      <If when={rows().length > 0} else={<If when={missing()} else={<Empty label={loading() ? t("loading") : t("empty")} />}>
        {missingView()}
      </If>}>
        <List class="flex-1 min-h-0" each={rows()} keyExtractor={row => row.identifier} estimatedItemSize={48}>
          {row =>
            <View testID={prefix + "-row-" + row().identifier}
              class="min-h-12 flex-row flex-wrap items-center gap-3 border-b border-border px-4 py-2">
              <Text class={"flex-1 " + font}>{row().identifier}</Text>
              <If when={!!row().vendor}><Text class="text-sm text-muted-foreground">{row().vendor}</Text></If>
              <If when={row().installed}>
                <Text class="text-sm text-muted-foreground">{t(row().local ? "sdkman.local" : "installed")}</Text>
              </If>
              <If when={row().current}>
                <Text testID={prefix + "-current-" + row().identifier}
                  class="text-sm text-muted-foreground">{t("sdkman.current")}</Text>
              </If>
              <Action id={prefix + "-change-" + row().identifier}
                label={t(row().installed ? "uninstall" : "install")}
                disabled={loading() || tasks.pending() || setup.pending() || !!error()}
                onPress={() => change(row().identifier, row().installed ? "uninstall" : "install")} />
            </View>
          }
        </List>
      </If>
      </If>
    </View>
  }
  return {
    page,
    refresh: load,
    loading: () => loading() || tasks.pending() || setup.pending(),
    pending: () => setup.pending() || tasks.pending() || sessions.owns(Sdkman.typeFlag),
    dispose: () => { disposed = true; tasks.dispose() },
  }
}
