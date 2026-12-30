import { serviceTargets } from "../../core/Module/StartupTargets"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { CommanderButton, RedisCommander } from "./Commander"
import { RedisFiles } from "./Files"
import type { Operations } from "./Wire"
import { redisNavigation } from "./Navigation"
import "./lang"
import { lazyService } from "../../core/Module/LazyService"
import { platform, View } from "nsh"
import { request, type Installation, type VersionPreferenceChange } from "../../bridge"
import { RedisSelection, type RedisPreferences } from "./Selection"
import { ModuleClient } from "../../bridge/ModuleClient"
import { type ModuleDefinition } from "../../core/AppModules"
import { DocumentController } from "../../core/Module/DocumentController"
import { InstalledController } from "../../core/Module/ModuleInstalledItem"
import { fail, notify } from "../../core/Notification"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage, { type ModuleTab } from "../../components/ModulePage/Index"
import VersionManager from "../../components/VersionManager/Index"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import ServiceManager from "../../components/ServiceManager/Index"
import { shellTerminal } from "../../components/Terminal/Provider"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { Action, confirm, panel } from "../../components/UI/index"
import { t } from "../../lang/index"

export function createRedisModule(sessions: TerminalSessions, mode: "product" | "validation" = "product"): ModuleDefinition {
  return lazyService({
    ...redisNavigation,
    capabilities: ["installations", "packageCatalog", "check", "service", "config", "logs", "terminal"],
  }, (current) => createRuntime(sessions, current, mode))
}

function createRuntime(sessions: TerminalSessions, current: () => boolean, mode: "product" | "validation") {
  const redis = new ModuleClient<Installation, Operations>("redis")
  const commander = new RedisCommander({
    open: () => redis.specific("commanderOpen", {}),
    status: () => redis.specific("commanderStatus", {}),
  }, current)
  const selection = new RedisSelection({
    read: () => request<RedisPreferences>("redisPreferences.get"),
    save: (value, expected) => request<RedisPreferences>(
      "redisPreferences.saveChecked", { value, expected } satisfies VersionPreferenceChange),
  }, current)
  const service = new InstalledController<Installation>({
    scan: (force) => redis.scanReport(selection.directories(), force),
    confirmedSelection: selection.confirmed,
    status: redis.status,
    control: async (action, bin, interactive) => {
      if (mode === "product" && action === "start" && bin !== selection.confirmed()) {
        await selectVersion(bin)
        if (!current() || selection.confirmed() !== bin) throw new Error(t("notSelected"))
      }
      return redis.control(action, bin, interactive)
    },
    startVersion: redis.startVersion, stopVersion: redis.stopVersion,
    restartSaved: redis.restartSaved,
    check: { run: redis.check, checked: (output) => notify("checkOk", output) },
    fail,
  }, current)
  const check = {
    disabled: () => !service.selected() || service.serviceBusy(),
    run: () => void service.serviceAction("check"),
  }
  const save = service.saveWithRestart(redis.saveConfig)
  const discard = () => confirm(t("reload"), t("discard"))
  const files = mode === "product" ? new RedisFiles({
    current: service.current, target: bin => redis.specific("documentTarget", { bin }),
    read: redis.readConfig, save, discard, tools: target => redis.configToolsFor(target),
    log: redis.readLog, clear: redis.clearLog, clearConfirmed: redis.clearConfirmedLog, reveal: redis.revealLog, check,
  }) : undefined
  const legacy = files ? undefined : new DocumentController({
    read: redis.readConfig, save, discard,
    saved: file => notify("saved", file.path), fail,
  })
  const catalogs = new PackageSources(platform.os, false, redis)
  const navigation = versionTabs(catalogs.options.length > 0)
  const scan = async (force = true) => {
    try {
      await selection.load()
    } catch (error) {
      if (current()) fail(error)
      return false
    }
    if (!current()) return false
    const completed = await service.scan(force)
    if (completed && current()) navigation.scanned(service.selected())
    return completed
  }
  async function selectVersion(bin: string): Promise<void> {
    const verified = (path: string) => service.installations().some(item => item.bin === path)
    await selection.choose(bin, verified)
    if (current()) service.selected.set(verified(selection.confirmed()) ? selection.confirmed() : "")
  }
  const provider = {
    name: "Redis",
    installations: service.installations,
    issues: service.issues,
    staleInstallations: service.staleInstallations,
    scanError: service.scanError,
    openInstallation: redis.openInstallation,
    notes: { get: selection.note, save: selection.saveNote },
    directories: {
      get: selection.directories,
      choose: redis.chooseScanDirectory,
      load: () => selection.load(true),
      save: selection.saveDirectories,
      refresh: async () => current() && service.refreshAfterChange(),
    },
    moduleId: "redis",
    environment: true,
    aliases: true,
    selected: service.selected,
    selectVersion: (bin: string) => {
      void selectVersion(bin).catch(error => { if (current()) fail(error) })
    },
    fetching: service.fetching,
    scan,
    service: { status: service.service, busy: service.serviceBusy, run: service.serviceAction },
  }
  const terminal = {
    ...shellTerminal("shell", {
      module: "redis",
      onExit: () => {
        void service.refreshAfterChange()
      },
    }),
    title: () => "Redis · " + t("terminal"),
  }
  const operations = new CatalogOperations(sessions, catalogs, {module: "redis", label: "Redis", installed: service.refreshAfterChange})
  const versions = {catalogs, operations, homepage:platform.os === "macos" ? {label:"Redis releases", url:"https://github.com/redis-windows/redis-windows/releases"} : undefined}
  const tabs: ModuleTab[] = [
    {
      id: "service",
      title: () => t("service"),
      page: () => <ServiceManager provider={provider} tools={() => <If when={mode === "product" && service.running()}><CommanderButton commander={commander} /></If>} onNavigate={catalogs.options.length ? navigation.choose : undefined} />,
    },
    ...(catalogs.options.length ? [{id:"versions",title:()=>t("versions"),page:()=> <VersionManager provider={versions} />}] : []),
    {
      id: "config",
      title: () => t("config"),
      page: files?.config ?? (() => <Configuration tools={redis.configTools}
        editorId="redis-config-editor" document={legacy!} check={check} />),
    },
    {
      id: "serverLog",
      title: () => t("redis.serverLog"),
      page: files?.log ?? (() => (
        <LogView
          editorId="redis-server-log"
          label={t("redis.serverLog")}
          read={(cursor) => redis.readLog("server", cursor)}
          reveal={() => redis.revealLog("server")}
          clear={(cursor) => redis.clearConfirmedLog("server", cursor)}
          fail={fail}
        />
      )),
    },
    ...(mode === "validation" ? [{
      id: "terminal",
      title: () => t("terminal"),
      page: () => (
        <View class={panel + " items-start p-4"}>
          <Action
            id="redis-open-terminal"
            label={terminal.title()}
            onPress={() => sessions.show(terminal)}
          />
        </View>
      ),
    }] : []),
  ]
  return {
    page: () => (
      <ModulePage id="redis-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />
    ),
    service: {
      fetching: service.serviceBusy,
      running: service.running,
      disabled: () => service.serviceBusy() || (!service.running() && !service.selected()) || !service.service(),
      disabledReason: () => service.serviceBusy() ? "busy" : !service.selected() ? "notSelected" : "serviceStatusUnavailable",
      toggle: service.toggleService,
    },
    groupControl: service.groupControl,
    startupTargets: serviceTargets(service, () => scan(false)),
    initialize: async () => (await Promise.all([scan(false), service.refreshStatus()])).every(Boolean),
    monitor: () => service.serviceInUse() || commander.opening(),
    inUse: () => service.serviceInUse() || commander.opening() || !!files?.busy() || operations.pending() || sessions.owns("redis"),
    tick: () => { void service.refreshStatus(); void commander.tick() },
    refreshInstalled: () => void service.refreshAfterChange(),
    refreshVersionPreferences: () => {
      void selection.load(true).then(() => {
        if (current()) return service.refreshAfterChange()
      }).catch(fail)
    },
    dispose: () => {
      commander.dispose()
      operations.dispose()
      catalogs.dispose()
      service.invalidate()
    },
    dirty: files?.dirty ?? legacy!.dirty,
  }
}
