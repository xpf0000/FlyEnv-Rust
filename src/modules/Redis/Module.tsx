import { redisNavigation } from "./Navigation"
import "./lang"
import { lazyService } from "../../core/Module/LazyService"
import { platform, signal, View } from "nsh"
import { request, type Installation } from "../../bridge"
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
import { PackageSources } from "../../components/VersionManager/PackageSources"
import ServiceManager from "../../components/ServiceManager/Index"
import { shellTerminal } from "../../components/Terminal/Provider"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { Action, confirm, panel } from "../../components/UI/index"
import { t } from "../../lang/index"

export function redisVersionTabs(hasSources: boolean) {
  const tab = signal("service")
  let awaitingSelection = true
  return {
    tab,
    choose(id: string) { awaitingSelection = false; tab.set(id) },
    scanned(bin: string) {
      if (!awaitingSelection) return
      awaitingSelection = false
      if (!bin && hasSources) tab.set("versions")
    },
  }
}

export function createRedisModule(sessions: TerminalSessions): ModuleDefinition {
  return lazyService({
    ...redisNavigation,
    capabilities: ["installations", "packageCatalog", "check", "service", "config", "logs", "terminal"],
  }, (current) => createRuntime(sessions, current))
}

function createRuntime(sessions: TerminalSessions, current: () => boolean) {
  const redis = new ModuleClient("redis")
  const selection = new RedisSelection({
    read: () => request<RedisPreferences>("redisPreferences.get"),
    save: (profile) => request<RedisPreferences>("redisPreferences.save", profile),
  }, current)
  const service = new InstalledController<Installation>({
    scan: (force) => redis.scanReport([], force),
    confirmedSelection: selection.confirmed,
    status: redis.status,
    control: redis.control,
    restartSaved: redis.restartSaved,
    check: { run: redis.check, checked: (output) => notify("checkOk", output) },
    fail,
  }, current)
  const document = new DocumentController({
    read: redis.readConfig,
    save: service.saveWithRestart(redis.saveConfig),
    discard: () => confirm(t("reload"), t("discard")),
    saved: (file) => notify("saved", file.path),
    fail,
  })
  const catalogs = new PackageSources(platform.os, false, redis)
  const navigation = redisVersionTabs(catalogs.options.length > 0)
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
  const provider = {
    name: "Redis",
    installations: service.installations,
    issues: service.issues,
    staleInstallations: service.staleInstallations,
    scanError: service.scanError,
    openInstallation: redis.openInstallation,
    environment: true,
    aliases: true,
    selected: service.selected,
    selectVersion: (bin: string) => {
      const verified = (path: string) => service.installations().some(item => item.bin === path)
      void selection.choose(bin, verified).then(() => {
        if (current()) service.selected.set(verified(selection.confirmed()) ? selection.confirmed() : "")
      }).catch(error => { if (current()) fail(error) })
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
  const versions = {catalogs, homepage:platform.os === "macos" ? {label:"Redis releases", url:"https://github.com/redis-windows/redis-windows/releases"} : undefined}
  const tabs: ModuleTab[] = [
    {
      id: "service",
      title: () => t("service"),
      page: () => <ServiceManager provider={provider} onVersions={catalogs.options.length ? () => navigation.choose("versions") : undefined} />,
    },
    ...(catalogs.options.length ? [{id:"versions",title:()=>t("versions"),page:()=> <VersionManager provider={versions} />}] : []),
    {
      id: "config",
      title: () => t("config"),
      page: () => (
        <Configuration
          tools={redis.configTools}
          editorId="redis-config-editor"
          document={document}
          check={{
            disabled: () => !service.selected() || service.serviceBusy(),
            run: () => void service.serviceAction("check"),
          }}
        />
      ),
    },
    {
      id: "serverLog",
      title: () => t("redis.serverLog"),
      page: () => (
        <LogView
          editorId="redis-server-log"
          label={t("redis.serverLog")}
          read={(cursor) => redis.readLog("server", cursor)}
          reveal={() => redis.revealLog("server")}
          clear={() => redis.clearLog("server")}
          fail={fail}
        />
      ),
    },
    {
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
    },
  ]
  return {
    page: () => (
      <ModulePage id="redis-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />
    ),
    service: {
      running: service.running,
      disabled: () => service.serviceBusy() || (!service.running() && !service.selected()) || !service.service(),
      disabledReason: () => service.serviceBusy() ? "busy" : !service.selected() ? "notSelected" : "serviceStatusUnavailable",
      toggle: service.toggleService,
    },
    initialize: async () => (await Promise.all([scan(false), service.refreshStatus()])).every(Boolean),
    monitor: service.serviceInUse,
    inUse: () => service.serviceInUse() || sessions.owns("redis"),
    tick: () => void service.refreshStatus(),
    refreshInstalled: () => void service.refreshAfterChange(),
    dispose: () => {
      catalogs.dispose()
      service.invalidate()
    },
    dirty: document.dirty,

  }
}
