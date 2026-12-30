import { cleanup, openUrl, signal } from "nsh"
import { BackendError, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { confirm, IconButton } from "../../components/UI"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { messageError, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("qdrant", {
  register: ["Register existing Qdrant data", "登记已有 Qdrant 数据"],
  registered: ["Data registered. Start Qdrant when ready.", "已登记数据，可手动启动 Qdrant。"],
  startExisting: ["Register and start Qdrant?", "登记并启动 Qdrant？"],
  unavailable: ["Cannot verify this Qdrant installation. Check its original storage and snapshots before starting.", "无法核实此安装的数据库。请检查原来的 storage 和 snapshots 目录是否完整。"],
  occupied: ["Close the previous Qdrant instance before registering its data.", "请先关闭原 Qdrant 实例，再登记其数据。"],
  backup: ["Stop the previous server and back up this installation first. Confirm to register its local storage and snapshots with FlyEnv.", "请先停止原服务并备份此安装目录。确认后，FlyEnv 将登记其中的本地数据库和快照。"],
  out: ["Log", "日志"],
  error: ["Error Log", "错误日志"],
  dashboard: ["Open Qdrant dashboard", "打开 Qdrant 仪表盘"],
  missing: ["No config file found, please reselect the version", "未找到配置文件, 请重新选择版本"],
  cleanup: ["Qdrant was removed. Some files remain.", "已移除 Qdrant，仍有部分文件需要清理。"],
})

const cancelled = Symbol("Qdrant registration cancelled")

function report(error: unknown) {
  if (error === cancelled) return
  if (error instanceof BackendError) {
    if (error.code === "ownership" && error.message.startsWith("Cannot confirm Qdrant storage"))
      return messageError(t("qdrant.unavailable"))
    if (error.code === "inUse" && error.message.startsWith("Close the previous Qdrant instance"))
      return messageError(t("qdrant.occupied"))
  }
  messageError(error)
}

type Client = ModuleClient<Installation, Operations>

async function registerData(client: Client, bin: string, revision: string, active: () => boolean, start: boolean) {
  const title = t(start ? "qdrant.startExisting" : "qdrant.register")
  if (!active() || !await confirm(title, t("qdrant.backup") + "\n" + bin) || !active()) return false
  await client.specific("registerStorage", { bin, revision })
  return active()
}

function ExistingStorage(p: { client: Client; bin: string }) {
  const revision = signal<string | null>(null)
  const busy = signal(false)
  const bin = p.bin
  let active = true
  cleanup(() => { active = false })
  const inspect = async () => {
    const id = await p.client.specific("storagePreview", { bin })
    if (active) revision.set(id)
  }
  void inspect().catch(error => { if (active) report(error) })
  const register = async () => {
    const id = revision()
    if (!id || busy()) return
    busy.set(true)
    try {
      if (!await registerData(p.client, bin, id, () => active, false)) return
      if (active) revision.set(null)
      notify("qdrant.registered")
    } catch (error) {
      if (active) {
        report(error)
        revision.set(null)
        await inspect()
      }
    } finally {
      if (active) busy.set(false)
    }
  }
  return <If when={!!revision()}>
    <IconButton id="qdrant-register" name="folder" label={t("qdrant.register")}
      disabled={busy()} onPress={() => void register().catch(report)} />
  </If>
}

export function createQdrantModule() {
  return lazyService({
    typeFlag: "qdrant", moduleType: "dataBaseServer", label: { en: "Qdrant", zh: "Qdrant" },
    icon: "qdrant", asideIndex: 13, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("qdrant")
    // The table commits the selected row before control. Named startup targets
    // use startVersion directly and cannot silently take ownership of a store.
    const control: Client["control"] = async (action, bin) => {
      if (action === "start") {
        const revision = await client.specific("storagePreview", { bin })
        if (!current() || (revision && !await registerData(client, bin, revision, current, true))) throw cancelled
      }
      return client.control(action, bin)
    }
    const table = serviceInstallationTable("qdrant", "Qdrant", { ...client, control }, current, {
      onError: report,
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    provider.keepColumns = true
    provider.versionLabelOnly = true
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("qdrant", "Qdrant", client, table)
    const RemovalPrompt = removal.view
    const versions = { static: source, homepage: {
      label: "Qdrant", url: "https://github.com/qdrant/qdrant/releases",
    } }
    const files = new VersionDocuments({
      current: list.current,
      target: async bin => ({ kind: bin, bin, logs: { out: "out", error: "error" } }),
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig),
      missingMessage: error => error instanceof BackendError && error.code === "missing" ? t("qdrant.missing") : undefined,
      tools: bin => client.configToolsFor(bin),
      log: client.readLog, clear: client.clearLog, clearConfirmed: client.clearConfirmedLog, reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
    }, {
      configId: "qdrant-config-editor", language: "yaml",
      documentation: "https://github.com/qdrant/qdrant/blob/master/config/config.yaml",
      logId: "qdrant-out-log", logLabel: () => t("qdrant.out"), logName: "out",
    })
    const member = () => {
      const status = list.service()
      return status?.state === "running" && !status.error && status.bin &&
        list.installations().some(item => item.bin === status.bin) ? status.bin : ""
    }
    const dashboard = async () => {
      const bin = member()
      const before = list.service()
      if (!bin || !before?.pid || list.serviceBusy()) return
      const url = await client.specific("dashboardUrl", { bin })
      if (!url || !current() || !(await list.refreshStatus())) return
      const after = list.service()
      if (current() && !list.serviceBusy() && member() === bin &&
        after?.generation === before.generation && after.pid === before.pid) await openUrl(url)
    }
    const tabs = [
      {id: "service", title: () => t("service"), page: () =>
        <ServiceManager showServiceStatus={false} provider={provider} onNavigate={navigation.choose}
          tools={() => <>
            <Each of={list.current() && list.service() && !list.serviceInUse() ? [list.selected()] : []} key={bin => bin}>
              {bin => <ExistingStorage client={client} bin={bin()} />}
            </Each>
            <If when={!!member()}>
              <IconButton id="qdrant-web" name="http" success size={20} label={t("qdrant.dashboard")}
                onPress={() => void dashboard().catch(report)} />
          </If></>} />},
      {id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></>},
      {id: "config", title: () => t("config"), page: files.config},
      {id: "out", title: () => t("qdrant.out"), page: files.log},
      {id: "error", title: () => t("qdrant.error"), page: () =>
        files.logPage("qdrant-error-log", () => t("qdrant.error"), "error")},
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="qdrant-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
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
      inUse: () => list.serviceInUse() || files.busy() || source.busy() || source.active(),
      dirty: files.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); list.invalidate() },
    }
  })
}
