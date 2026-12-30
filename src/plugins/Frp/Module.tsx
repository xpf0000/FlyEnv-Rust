// FlyEnv c39c72d plugins/frp{c,s}/render/{Module.ts,aside.vue,Index.vue,Logs.vue}.
import { cleanup, Image, openUrl, reduceMotion, Text, View } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { button, Glyph, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import VersionManager from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { parallelArchiveSource } from "../ParallelArchiveSource"
import { createDashboard, createProfiles } from "./Controller"
import { createDocuments } from "./Config"
import { ConfigList, Proxies } from "./Lists"
import type { Operations as ClientOperations } from "./frpc/Wire"
import type { Operations as ServerOperations } from "./frps/Wire"
import { tr } from "./lang"

export function createFrpcModule() {
  return lazyService({
    typeFlag: "frpc", moduleType: "networkTunnel", label: { en: "frp Client", zh: "frp Client" },
    icon: "frpc", asideIcon: { size: 18, contain: true }, asideIndex: 77,
    isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => createRuntime("frpc", current))
}

export function createFrpsModule() {
  return lazyService({
    typeFlag: "frps", moduleType: "networkTunnel", label: { en: "frp Server", zh: "frp Server" },
    icon: "frps", asideIcon: { size: 18, contain: true }, asideIndex: 76,
    isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => createRuntime("frps", current))
}

function createRuntime(id: "frpc" | "frps", current: () => boolean) {
  const title = id === "frpc" ? "frp Client" : "frp Server"
  const frpc = id === "frpc" ? new ModuleClient<Installation, ClientOperations>(id) : undefined
  const frps = id === "frps" ? new ModuleClient<Installation, ServerOperations>(id) : undefined
  const client = frpc ?? frps!
  const table = serviceInstallationTable(id, title, client, current, {
    switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
  })
  const { list, provider } = table
  provider.keepColumns = true
  provider.versionLabelOnly = true
  const navigation = versionTabs(true)
  const { source, removal } = parallelArchiveSource(client, table, {
    refreshCatalog: () => frpc ? frpc.specific("refreshCatalog", {}) : frps!.specific("refreshCatalog", {}),
    module: id, label: title, name: version => id + "-" + version,
    matches: (directory, bin, version) => bin === directory + "/" + id &&
      directory.endsWith("/" + id + "/packages/" + version),
  })
  const RemovalPrompt = removal.view
  const versions = { static: source, homepage: { label: title, url: "https://github.com/fatedier/frp/releases" } }
  const profiles = frpc && createProfiles(frpc, current, list,
    (path, kind) => FlyEnv.chooseCertificatePath(path, kind))
  const documents = createDocuments(id, client, list.saveWithRestart(client.saveConfig), profiles)
  const instance = () => {
    const state = list.service()
    if (!current() || state?.state !== "running" || !state.bin || list.serviceBusy() ||
      !list.installations().some(row => row.bin === state.bin)) return ""
    return JSON.stringify([state.bin, state.pid, state.generation])
  }
  const dashboard = frps && createDashboard(() => frps.specific("getDashboard", {}), openUrl, instance)
  function Dashboard() {
    if (!dashboard) return
    let visible = true
    cleanup(() => { visible = false })
    return <If when={!!instance()}>
      <Button testID="frps-dashboard" accessibilityLabel={tr("dashboard")} tooltip={<Tip text={tr("dashboard")} fileTool />}
        class={button + " ml-1 flex-row h-[26px] px-[3px]"} disabled={dashboard.opening()} onPress={() => void dashboard.show(() => visible)}>
        <If when={dashboard.opening()}><Image src={icon("Loading")}
          class={"mr-1.5 size-3.5 tint-success" + (reduceMotion() ? "" : " animate-spin")} /></If>
        <Glyph name="http" size={20} success />
      </Button>
    </If>
  }

  let configName = ""
  function choose(tab: string) {
    if (tab !== "config") configName = ""
    navigation.choose(tab)
  }
  const kind = id + ".log"
  const tabs = [
    { id: "service", title: () => t("service"), page: () =>
      <ServiceManager provider={provider} showServiceStatus={false} onNavigate={choose}
        tools={dashboard ? Dashboard : undefined} emptyState={() => <View class="h-[60px] items-center justify-center">
          <Text class="text-sm text-muted-foreground">{tr("noData")}</Text>
        </View>} /> },
    { id: "versions", title: () => t("versions"), page: () =>
      <><VersionManager provider={versions} /><RemovalPrompt /></> },
    ...profiles ? [
      { id: "proxies", title: () => tr("proxies"), page: () => <Proxies model={profiles} /> },
      { id: "profiles", title: () => tr("profiles"), page: () =>
        <ConfigList model={profiles} removal={documents.removal} edit={name => { configName = name; choose("config") }} /> },
    ] : [],
    { id: "config", title: () => t("config"), page: () => documents.page(configName) },
    { id: "logs", title: () => t("accessLog"), page: () =>
      <LogView editorId={id + "-log"} label={t("accessLog")} read={cursor => client.readLog(kind, cursor)}
        reveal={() => client.revealLog(kind)} clear={cursor => client.clearConfirmedLog(kind, cursor)} fail={fail} /> },
  ]
  function Page() {
    cleanup(() => { configName = "" })
    return <ModulePage id={id + "-tabs"} tabs={tabs} selected={navigation.tab()} onChange={choose} />
  }
  async function scan() {
    const ok = await list.scan(false)
    if (ok && current()) navigation.scanned(list.selected())
    return ok
  }
  return {
    page: () => <Page />,
    service: {
      fetching: list.serviceBusy,
      running: list.running,
      disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
      disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
      toggle: list.toggleService,
    },
    groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
    initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
    monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
    inUse: () => list.serviceInUse() || documents.busy() || profiles?.busy() || dashboard?.opening() || source.busy() || source.active(),
    dirty: documents.dirty, refreshInstalled: () => { void list.refreshAfterChange() },
    dispose: () => { removal.close(); source.dispose(); list.invalidate() },
  }
}
