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
import { button, confirm, Segments, Tip } from "../../components/UI"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Documents, Operations } from "./Wire"

registerMessages("tomcat", {
  log: ["Log", "日志"],
  access: ["Access Log", "访问日志"],
  console: ["Catalina Output", "Catalina 输出"],
  base: ["Open CATALINA_BASE", "打开 CATALINA_BASE"],
  logChanged: ["Reload the Tomcat log before clearing it.", "请重新加载 Tomcat 日志后再清空。"],
})

function BasePath(p: { bin: string; load(bin: string): Promise<Documents> }) {
  const path = signal("")
  let mounted = true
  cleanup(() => { mounted = false })
  void p.load(p.bin).then(result => {
    if (mounted) path.set(result.directory)
  }).catch(error => { if (mounted) fail(error) })
  return <If when={!!path()}>
    <View class="flex-row items-center min-w-0 gap-2 px-3 py-2">
      <Text class="text-xs text-muted-foreground shrink-0">CATALINA_BASE</Text>
      <Button testID="tomcat-base-directory" accessibilityLabel={t("tomcat.base") + " · " + path()}
        tooltip={<Tip text={path()} />} class={button + " min-w-0 shrink h-8 px-3 border border-border bg-card"}
        onPress={() => void FlyEnv.openServiceDataDirectory("tomcat", p.bin).catch(fail)}>
        <Text class="text-xs text-foreground" style={{ numberOfLines: 1, textOverflow: "ellipsis-middle" }}>{path()}</Text>
      </Button>
    </View>
  </If>
}

export function createTomcatModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "tomcat", moduleType: "webServer", label: { en: "Tomcat", zh: "Tomcat" },
    icon: "tomcat", asideIndex: 4, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "packageCatalog", "service", "check", "config", "logs"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("tomcat")
    const { list, provider } = serviceInstallationTable("tomcat", "Tomcat", client, current, {
      switchVersion: bin => client.control("start", bin),
    })
    const catalogs = new PackageSources(platform.os, false, client, ["brew"])
    const navigation = versionTabs(catalogs.options.length > 0)
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "tomcat", label: "Tomcat", installed: list.refreshAfterChange,
    })
    const versions = { catalogs, operations, homepage: { label: "Apache Tomcat", url: "https://tomcat.apache.org/" } }
    const load = (bin: string) => client.specific("documentTarget", {bin})
    const makeDocuments = (kind: "server" | "web") => new VersionDocuments({
      current: list.current,
      target: async bin => {
        const target = await load(bin)
        return {kind: target[kind], logs: {access: target.accessLog, console: target.consoleLog}}
      },
      read: client.readConfig,
      save: list.saveWithRestart(client.saveConfig),
      tools: key => client.configToolsFor(key),
      log: client.readLog,
      clear: client.clearLog,
      clearConfirmed: (key, cursor) => {
        if (!cursor) throw new Error(t("tomcat.logChanged"))
        return client.clearLog(key, cursor.id)
      },
      reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: {disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check")},
    }, {configId: `tomcat-${kind}-xml`, logId: "tomcat-access-log", logName: "access", logLabel: () => t("tomcat.access"), language: "xml"})
    const server = makeDocuments("server"), web = makeDocuments("web")
    const log = signal("access")
    const tabs = [
      {id: "service", title: () => t("service"), page: () => <View class="flex-1 min-w-0">
        <Each of={list.current() ? [list.current()!] : []} key={row => row.bin}>
          {row => <BasePath bin={row().bin} load={load} />}
        </Each>
        <ServiceManager provider={provider} onVersions={() => navigation.choose("versions")} />
      </View>},
      {id: "versions", title: () => t("versions"), page: () => <VersionManager provider={versions} />},
      {id: "server", title: () => "server.xml", page: server.config},
      {id: "web", title: () => "web.xml", page: web.config},
      {id: "logs", title: () => t("tomcat.log"), page: () => <View class="flex-1">
        <Segments id="tomcat-log-stream" value={log()} onChange={log.set}
          items={[{value: "access", title: t("tomcat.access")}, {value: "console", title: t("tomcat.console")}]} />
        <If when={log() === "access"} else={server.logPage("tomcat-console-log", () => t("tomcat.console"), "console")}>
          {server.log()}
        </If>
      </View>},
    ]
    const scan = async () => {
      const result = await list.scan(false)
      if (result && current()) navigation.scanned(list.selected())
      return result
    }
    return {
      page: () => <ModulePage id="tomcat-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      monitor: list.serviceInUse,
      inUse: () => list.serviceInUse() || server.busy() || web.busy() || operations.pending() || sessions.owns("tomcat"),
      dirty: () => server.dirty() || web.dirty(),
      tick: () => { void list.refreshStatus() },
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { operations.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
