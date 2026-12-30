import { cleanup, openUrl, platform, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { VersionDocuments } from "../../components/ModulePage/VersionDocuments"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { IconButton, Tip, confirm, font } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("consul", {
  cleanup: ["Consul was removed. Some files remain.", "已移除 Consul，仍有部分文件需要清理。"],
  open: ["Open Consul UI", "打开 Consul 界面"],
  directory: ["Data Directory", "数据目录"],
  choose: ["Choose data directory", "选择数据目录"],
  log: ["Log", "日志"],
})

type Client = ModuleClient<Installation, Operations>

// The usual directory controls belong to the running member. An imported
// directory without a receipt must be selectable before the first start.
function PendingDirectory(p: { client: Client; bin: string }) {
  const bin = p.bin
  const path = signal("")
  const choosing = signal(false)
  let mounted = true
  cleanup(() => { mounted = false })
  void p.client.specific("pendingStorage", { bin }).then(value => {
    if (mounted && value) path.set(value)
  }).catch(error => { if (mounted) fail(error) })
  const choose = async () => {
    if (choosing()) return
    choosing.set(true)
    try {
      const selected = await FlyEnv.chooseServiceDataDirectory("consul", bin)
      if (mounted && selected) path.set("")
    } catch (error) {
      if (mounted) fail(error)
    } finally {
      if (mounted) choosing.set(false)
    }
  }
  return <If when={!!path()}>
    <View class="flex-row min-w-0 shrink items-center gap-1">
      <Text class={font + " pl-3 shrink"} style={{ numberOfLines: 1 }}>{t("consul.choose")} · {path()}</Text>
      <IconButton name="edit" id="consul-choose" label={t("consul.choose")}
        disabled={choosing()} onPress={() => void choose()} />
    </View>
  </If>
}

function RunningTools(p: { client: Client; bin: string }) {
  const bin = p.bin
  let active = true
  cleanup(() => { active = false })
  const path = signal("")
  const choosing = signal(false)
  void p.client.specific("storage", { bin }).then(result => {
    if (active) path.set(result.path)
  }).catch(error => { if (active) fail(error) })
  const choose = async () => {
    if (choosing()) return
    choosing.set(true)
    try {
      const selected = await FlyEnv.chooseServiceDataDirectory("consul", bin)
      if (selected && active) path.set(selected)
    } catch (error) {
      if (active) fail(error)
    } finally {
      if (active) choosing.set(false)
    }
  }
  const web = async () => {
    const url = await p.client.specific("consoleUrl", { bin })
    if (active) await openUrl(url)
  }
  return (
    <View class="flex-row min-w-0 shrink items-center gap-1">
      <IconButton name="http" success size={20} id="consul-web" label={t("consul.open")} onPress={() => void web().catch(fail)} />
      <Text class={font + " pl-3"}>{t("consul.directory")}:</Text>
      <Button testID="consul-data" class="min-w-0 shrink rounded focus-visible:outline"
        disabled={!path()} accessibilityLabel={path()} tooltip={<Tip text={path()} />}
        onPress={() => void FlyEnv.openServiceDataDirectory("consul", bin).catch(fail)}>
        <Text class={font + " hover:text-warning"} style={{numberOfLines: 1}}>{path()}</Text>
      </Button>
      <IconButton name="edit" id="consul-choose" label={t("consul.choose")}
        disabled={!path() || choosing()} onPress={() => void choose()} />
    </View>
  )
}

export function createConsulModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "consul", moduleType: "serviceGovernance", label: { en: "Consul", zh: "Consul" },
    icon: "consul", asideIndex: 3, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "check", "config", "logs", "versions", "packageCatalog"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("consul")
    const table = serviceInstallationTable("consul", "Consul", client, current, {
      catalogSelection: true,
      switchVersion: (bin, interactive) => client.control("start", bin, interactive), bindRowStop: true, selectFirst: true,
    })
    const { list, provider } = table
    const navigation = versionTabs(true)
    const catalogs = new PackageSources(platform.os, true, client)
    const { source, removal } = managedArchiveSource("consul", "Consul", client, table)
    const RemovalPrompt = removal.view
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "consul", label: "Consul", tap: "hashicorp/tap", installed: list.refreshAfterChange,
    })
    const versions = { catalogs, operations, static: source, homepage: {
      label: "Consul", url: "https://developer.hashicorp.com/consul/install",
    } }
    const documents = new VersionDocuments({
      current: list.current,
      target: async bin => {
        const row = list.current()
        if (!row || row.bin !== bin) throw new Error(t("notSelected"))
        return { kind: row.version.split(".")[0] }
      },
      read: client.readConfig,
      save: list.saveWithRestart(client.saveConfig),
      tools: key => client.configToolsFor(key),
      log: client.readLog,
      clear: client.clearLog,
      clearConfirmed: client.clearConfirmedLog,
      reveal: client.revealLog,
      discard: () => confirm(t("reload"), t("discard")),
      check: { disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check") },
    }, {
      configId: "consul-config-editor", language: "json",
      logId: "consul-log", sharedLog: "consul", logLabel: () => t("consul.log"),
    })
    provider.versionLabelOnly = true
    const runningMember = () => {
      const owner = list.service()
      return owner?.state === "running" && !owner.error && owner.bin &&
        list.installations().some(row => row.bin === owner.bin) ? [owner.bin] : []
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} onNavigate={navigation.choose} tools={() =>
          <If when={!!runningMember().length} else={
            <Each of={list.current() ? [list.current()!.bin] : []} key={bin => bin}>
              {bin => <PendingDirectory client={client} bin={bin()} />}
            </Each>}>
            <Each of={runningMember()} key={bin => bin}>
              {bin => <RunningTools client={client} bin={bin()} />}
            </Each>
          </If>} /> },
      { id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "config", title: () => t("config"), page: documents.config },
      { id: "logs", title: () => t("consul.log"), page: documents.log },
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="consul-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, inUse: () => list.serviceInUse() || documents.busy() ||
        source.busy() || source.active() || operations.pending() || sessions.owns("consul"), dirty: documents.dirty,
      tick: () => { void list.refreshStatus() }, refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); operations.dispose(); catalogs.dispose(); list.invalidate() },
    }
  })
}
