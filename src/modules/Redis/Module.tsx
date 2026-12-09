import "./lang"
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
  const redis = new ModuleClient("redis")
  const service = new InstalledController<Installation>({
    scan: () => redis.scan([]),
    status: redis.status,
    control: redis.control,
    check: redis.check,
    checked: (output) => notify("checkOk", output),
    fail,
  })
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
    selected: service.selected,
    selectVersion: (bin: string) => service.selected.set(bin),
    fetching: service.fetching,
    scan: service.scan,
    service: { status: service.service, busy: service.serviceBusy, run: service.serviceAction },
  }
  const terminal = {
    ...shellTerminal("redis-shell", { module: "redis" }),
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
            onPress={() =>
              sessions.show(
                terminal,
                sessions.known().some((s) => s.target.key === terminal.key),
              )
            }
          />
        </View>
      ),
    },
  ]
  return {
    typeFlag: "redis",
    moduleType: "cacheAndQueue",
    label: { en: "Redis", zh: "Redis" },
    icon: "redis",
    asideIndex: 11,
    isService: true,
    isTray: true,
    capabilities: ["service", "config", "logs", "terminal"],
    page: () => (
      <ModulePage id="redis-tabs" tabs={tabs} selected={tab()} onChange={(id) => tab.set(id)} />
    ),
    service: {
      running: service.running,
      disabled: () => service.serviceBusy() || !service.selected() || !service.service(),
      toggle: service.toggleService,
    },
    initialize: () => {
      void service.scan()
      void service.refreshStatus()
    },
    tick: () => void service.refreshStatus(),
    refreshInstalled: () => void service.scan(),
    dirty: document.dirty,
    stopForExit: async () =>
      !service.serviceBusy() &&
      (!service.running() ||
        (await service.serviceAction("stop", service.service()?.bin ?? service.selected()))),
  }
}
