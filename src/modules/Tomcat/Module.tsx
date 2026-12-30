import { tomcatFiles, type FileAccess } from "./Files"
import { cleanup, platform, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { confirm, font, IconButton, Tip } from "../../components/UI"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { lazyService } from "../../core/Module/LazyService"
import { ownedServiceControls } from "../../core/Module/OwnedServiceControls"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Documents, Operations } from "./Wire"
import { bindDeployment, type CompleteTrust } from "./Deployment"

registerMessages("tomcat", {
  empty: ["No Data", "暂无数据"],
  log: ["Log", "日志"],
  console: ["Catalina Output", "Catalina 输出"],
  choose: ["Choose CATALINA_BASE", "选择 CATALINA_BASE"],
  base: ["Open CATALINA_BASE", "打开 CATALINA_BASE"],
  logChanged: ["Reload the Tomcat log before clearing it.", "请重新加载 Tomcat 日志后再清空。"],
})

function BasePath(p: { bin: string; load(bin: string): Promise<Documents> }) {
  const path = signal("")
  let mounted = true
  cleanup(() => { mounted = false })
  const choosing = signal(false)
  const choose = async () => {
    if (choosing()) return
    choosing.set(true)
    try {
      const selected = await FlyEnv.chooseServiceDataDirectory("tomcat", p.bin)
      if (mounted && selected) path.set(selected)
    } catch (error) {
      if (mounted) fail(error)
    } finally {
      if (mounted) choosing.set(false)
    }
  }
  void p.load(p.bin).then(result => {
    if (mounted && !path()) path.set(result.directory)
  }).catch(error => { if (mounted && !path()) fail(error) })
  return <View class="flex-row items-center min-w-0 shrink gap-1 pl-4">
    <Text class={font + " shrink-0"}>CATALINA_BASE: </Text>
    <If when={!!path()}>
      <Button testID="tomcat-base-directory" accessibilityLabel={t("tomcat.base") + " · " + path()}
        tooltip={<Tip text={path()} />} class="min-w-0 shrink rounded focus-visible:outline"
        onPress={() => void FlyEnv.openServiceDataDirectory("tomcat", p.bin).catch(fail)}>
        <Text class={font + " hover:text-warning"} style={{ numberOfLines: 1, textOverflow: "ellipsis-middle" }}>{path()}</Text>
      </Button>
    </If>
    <IconButton name="edit" id="tomcat-choose" label={t("tomcat.choose")}
      disabled={choosing()} onPress={() => void choose()} />
  </View>
}

export function createTomcatModule(sessions: TerminalSessions,
  trust?: (current: () => boolean) => CompleteTrust, enableWriter?: () => Promise<boolean>, access?: FileAccess) {
  return lazyService({
    typeFlag: "tomcat", moduleType: "webServer", label: { en: "Tomcat", zh: "Tomcat" },
    icon: "tomcat", asideIcon: { size: 20, contain: true }, asideIndex: 4, isService: true, isTray: true, platforms: ["macOS", "Windows", "Linux"],
    capabilities: ["installations",
      ...(platform.os !== "windows" ? ["versions" as const] : []),
      ...(platform.os !== "windows" ? ["packageCatalog" as const] : []),
      "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("tomcat")
    bindDeployment(client, current, trust?.(current), enableWriter, fail)
    const table = serviceInstallationTable("tomcat", "Tomcat", client, current, {
      catalogSelection: true,
      selectFirst: true, bindRowStop: true, retryRestart: true,
      switchVersion: (bin, interactive) => client.control("start", bin, interactive),
    })
    const { list, provider } = table
    provider.keepColumns = true
    // Tomcat uses the two standard EXT commands and supplies no extra actions.
    provider.commandsFirst = true
    provider.rowActions = () => []
    // ServiceStart removes the early-exit handler after startup. Keep the
    // supervisor diagnostic available to callers, but omit it from the table.
    if (provider.service) {
      const status = provider.service.status
      provider.service.status = () => {
        const state = status()
        return state?.state === "error" && state.error?.startsWith("Tomcat exited (")
          ? { ...state, error: null } : state
      }
    }
    const { source, removal } = managedArchiveSource("tomcat", "Tomcat", client, table, {
      current, executable: "bin/catalina.sh",
    })
    const Removal = removal.view
    const mac = platform.os === "macos"
    const catalogs = new PackageSources(platform.os, mac, client, ["brew"])
    const navigation = versionTabs(catalogs.options.length > 0)
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "tomcat", label: "Tomcat", inlineBrew: true, installed: list.refreshAfterChange,
    })
    const versions = { catalogs, operations, static: mac ? source : undefined, homepage: { label: "Apache Tomcat", url: "https://tomcat.apache.org/" } }
    const load = (bin: string) => client.specific("documentTarget", {bin})
    const files = tomcatFiles(client, access)
    const makeDocuments = (kind: "server" | "web") => new VersionDocuments({
      current: list.current,
      target: async bin => {
        const target = await load(bin)
        return {kind: target[kind], logs: {console: target.consoleLog}}
      },
      ...files,
      save: list.saveWithRestart(files.save),
      clearConfirmed: (key, cursor) => {
        if (!cursor) throw new Error(t("tomcat.logChanged"))
        return files.clear(key, cursor.id)
      },
      discard: () => confirm(t("reload"), t("discard")),
      refreshOnOpen: true,
    }, {configId: `tomcat-${kind}-xml`, fileCard: true, monacoLogLayout: true,
      logId: "tomcat-console-log", logName: "console", logLabel: () => t("tomcat.console"), language: "xml"})
    const server = makeDocuments("server"), web = makeDocuments("web")
    const tabs = [
      {id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose}
          emptyState={() => <View class="h-[60px] items-center justify-center">
            <Text class="text-sm text-muted-foreground">{t("tomcat.empty")}</Text>
          </View>}
          tools={() =>
          <If when={!!list.current()} else={<View class="flex-row items-center gap-1 pl-4">
            <Text class={font}>CATALINA_BASE: {t("notSelected")}</Text>
            <IconButton name="edit" id="tomcat-choose" label={t("tomcat.choose")}
              onPress={() => void FlyEnv.chooseConfigDirectory("").catch(fail)} />
          </View>}>
            <Each of={list.current() ? [list.current()!] : []} key={row => row.bin}>
              {row => <BasePath bin={row().bin} load={load} />}
            </Each>
          </If>} />},
      {id: "versions", title: () => t("versions"), page: () => <><VersionManager provider={versions} /><Removal /></>},
      {id: "server", title: () => "server.xml", page: server.config},
      {id: "web", title: () => "web.xml", page: web.config},
      {id: "logs", title: () => t("tomcat.log"), page: server.log},
    ]
    const scan = async () => {
      const result = await list.scan(false)
      if (result && current()) navigation.scanned(list.selected())
      return result
    }
    const controls = ownedServiceControls(list, scan)
    return {
      page: () => <ModulePage id="tomcat-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: controls.service,
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      groupControl: controls.groupControl,
      startupTargets: async () => (await serviceTargets(list, scan, { switchVersion: true })()).map(target => ({
        ...target,
        async run(action: "start" | "stop", interactive: boolean) {
          // Module.onItemStart selects the group member even on a cold start.
          if (action === "start" && target.bin && !list.running()) {
            if (!await list.serviceAction(action, target.bin, false, interactive) || target.state() !== "running")
              throw new Error(list.service()?.error || t("operationFailed"))
            return
          }
          await target.run(action, interactive)
        },
      })),
      monitor: controls.monitor,
      inUse: () => controls.monitor() || server.busy() || web.busy() || source.active() || source.busy() ||
        operations.pending() || sessions.owns("tomcat"),
      dirty: () => server.dirty() || web.dirty(),
      tick: () => { void list.refreshStatus() },
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); operations.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
