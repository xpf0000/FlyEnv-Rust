import { effect, Image, openUrl, reduceMotion, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { BackendError, type Installation, type InstallationIssue } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { icon } from "../../components/UI/icons"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { messageError } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { createDocuments } from "./Documents"
import { createJavaColumn, UnsupportedVersion } from "./JavaColumn"
import type { Operations } from "./Wire"

registerMessages("neo4j", {
  portUnavailable: ["Neo4j cannot use port {port}", "Neo4j 无法使用端口 {port}"],
  exited: ["Neo4j stopped unexpectedly", "Neo4j 意外退出"],
  browserUnavailable: ["Neo4j Browser is unavailable", "Neo4j 浏览器不可用"],
  configNotFound: ["No config file found, please reselect the version", "未找到配置文件, 请重新选择版本"],
  empty: ["No Data", "暂无数据"],
  log: ["Log", "日志"],
  openWeb: ["Open Neo4j Browser", "打开 Neo4j 浏览器"],
})

function report(error: unknown) {
  if (error instanceof BackendError && error.code === "port") {
    const match = /^Neo4j port (\d+):/.exec(error.message)
    if (match) return messageError(t("neo4j.portUnavailable", { port: match[1] }))
  }
  messageError(error)
}

function unsupportedVersion(issue: InstallationIssue) {
  if (issue.error.code !== "version") return undefined
  return /^Neo4j (\d+\.\d+\.\d+) is not supported; minimum version is 5\.23\.0$/.exec(issue.error.message)?.[1]
}

export function createNeo4jModule(openJava: () => void) {
  return lazyService({
    typeFlag: "neo4j", moduleType: "dataBaseServer",
    label: { en: "Neo4j", zh: "Neo4j" }, icon: "neo4j",
    asideIcon: { size: 20 }, asideIndex: 52, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("neo4j")
    const table = serviceInstallationTable("neo4j", "Neo4j", client, current, {
      onError: report,
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    // Polling, Browser and startup groups can share a pending status request.
    // A failed command already reports through onError. Only report a lost running JVM here.
    const exited = signal<number | null>(null)
    const refresh = list.refreshStatus
    list.refreshStatus = async () => {
      const before = list.service()
      if (!await refresh() || !current()) return false
      const after = list.service()
      if (before?.state === "running" && after?.state === "error" && after.error &&
          before.generation === after.generation && exited() !== after.generation && !list.serviceBusy()) {
        exited.set(after.generation)
        messageError(after.error, "neo4j.exited")
      }
      return true
    }
    const service = provider.service
    if (service) {
      const status = service.status
      service.status = () => {
        const row = status()
        return row?.state === "error" && row.generation === exited() ? { ...row, error: null } : row
      }
    }
    const java = createJavaColumn(client, current, bin => {
      const service = list.service()
      return list.serviceBusy() || (service?.bin === bin &&
        (service.state === "running" || service.state === "starting" || service.state === "stopping"))
    }, openJava)
    provider.keepColumns = true
    provider.issueVersion = unsupportedVersion
    provider.rowColumn = {
      label: "Java", width: 160, clipTrigger: true, content: java.content,
      issueContent: issue => unsupportedVersion(issue) ? <UnsupportedVersion /> : null,
    }
    provider.scan = async () => {
      const scanned = await list.scan()
      if (scanned && current()) await java.refresh(true)
      return scanned
    }

    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("neo4j", "Neo4j", client, table, {
      prefix: "neo4j", executable: "bin/neo4j",
    })
    const RemovalPrompt = removal.view
    const versions = {
      static: source,
      homepage: { label: "Neo4j", url: "https://neo4j.com/deployment-center/" },
    }
    const files = createDocuments(client, list.current, list.saveWithRestart(client.saveConfig))
    const opening = signal(false)
    const hasRunningRow = () => list.running() &&
      list.installations().some(item => item.bin === list.service()?.bin)
    const openWeb = async () => {
      const before = list.service()
      if (opening() || !hasRunningRow() || !before?.pid) return
      opening.set(true)
      try {
        const url = await client.specific("webUrl", {})
        if (!current() || !(await list.refreshStatus())) return
        const after = list.service()
        if (!current() || after?.state !== "running" || after.pid !== before.pid ||
          after.generation !== before.generation) return
        if (!url) {
          messageError(t("neo4j.browserUnavailable"))
          return
        }
        await openUrl(url)
      } catch (error) {
        if (current()) report(error)
      } finally {
        if (current()) opening.set(false)
      }
    }
    function Service() {
      effect(() => {
        if (list.installations().length && !list.fetching()) void java.refresh()
      })
      return <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose}
        emptyState={() => <View class="h-[60px] items-center justify-center">
          <Text class="text-sm text-muted-foreground">{t("neo4j.empty")}</Text>
        </View>}
        tools={() => <If when={hasRunningRow()}>
          <Button testID="neo4j-web" class={"ml-1 items-center justify-center rounded focus-visible:ring-2 focus-visible:ring-ring" +
              (opening() ? " size-5" : " size-[26px]")}
            accessibilityLabel={t("neo4j.openWeb")} disabled={opening()} busy={opening()}
            onPress={() => void openWeb()}>
            <Image src={icon(opening() ? "Loading" : "http")}
              class={"size-5 tint-[#01cc74]" + (opening() && !reduceMotion() ? " animate-spin" : "")} />
          </Button>
        </If>} />
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: Service },
      { id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "config", title: () => t("config"), page: files.Config },
      { id: "logs", title: () => t("neo4j.log"), page: files.Logs },
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="neo4j-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse,
      tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || java.busy() || files.busy() || opening() || source.busy() || source.active(),
      dirty: files.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); list.invalidate() },
    }
  })
}
