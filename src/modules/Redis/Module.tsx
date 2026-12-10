import { redisNavigation } from "./Navigation"
import "./lang"
import { lazyService } from "../../core/Module/LazyService"
import { signal, View } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { type ModuleDefinition } from "../../core/AppModules"
import { DocumentController } from "../../core/Module/DocumentController"
import { InstalledController } from "../../core/Module/ModuleInstalledItem"
import { fail, notify } from "../../core/Notification"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage, { type ModuleTab } from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { shellTerminal } from "../../components/Terminal/Provider"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { Action, confirm, panel } from "../../components/UI/index"
import { t } from "../../lang/index"

export function createRedisModule(sessions: TerminalSessions): ModuleDefinition {
  return lazyService({
    ...redisNavigation,
    capabilities: ["installations", "check", "service", "config", "logs", "terminal"],
  }, (current) => createRuntime(sessions, current))
}

function createRuntime(sessions: TerminalSessions, current: () => boolean) {
  const redis = new ModuleClient("redis")
  const service = new InstalledController<Installation>({
    scan: (force) => redis.scanReport([], force),
    status: redis.status,
    control: redis.control,
    check: { run: redis.check, checked: (output) => notify("checkOk", output) },
    fail,
  }, current)
  const document = new DocumentController({
    read: redis.readConfig,
    save: redis.saveConfig,
    discard: () => confirm(t("reload"), t("discard")),
    saved: (file) => notify("saved", file.path),
    fail,
  })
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
    selectVersion: (bin: string) => service.selected.set(bin),
    fetching: service.fetching,
    scan: service.scan,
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
  const tab = signal("service")
  const tabs: ModuleTab[] = [
    {
      id: "service",
      title: () => t("service"),
      page: () => <ServiceManager provider={provider} />,
    },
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
      <ModulePage id="redis-tabs" tabs={tabs} selected={tab()} onChange={(id) => tab.set(id)} />
    ),
    service: {
      running: service.running,
      disabled: () => service.serviceBusy() || (!service.running() && !service.selected()) || !service.service(),
      disabledReason: () => service.serviceBusy() ? "busy" : !service.selected() ? "notSelected" : "serviceStatusUnavailable",
      toggle: service.toggleService,
    },
    initialize: async () => (await Promise.all([service.scan(false), service.refreshStatus()])).every(Boolean),
    monitor: () => service.running() || service.serviceBusy(),
    inUse: () => service.running() || service.serviceBusy() || sessions.owns("redis"),
    tick: () => void service.refreshStatus(),
    refreshInstalled: () => void service.refreshAfterChange(),
    dirty: document.dirty,

  }
}
