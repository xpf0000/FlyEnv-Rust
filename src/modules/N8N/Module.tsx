import { openUrl } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import { IconButton } from "../../components/UI"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { createConfig } from "./Config"
import { createManager } from "./Manager"
import { createUsers } from "./Users"
import { userText } from "./UserLang"
import type { Operations } from "./Wire"

registerMessages("n8n", { dashboard: ["Open dashboard", "打开控制台"], log: ["Log", "日志"] })

export function createN8nModule() {
  return lazyService({
    typeFlag: "n8n", moduleType: "ai", label: { en: "n8n", zh: "n8n" },
    icon: "n8n", asideIcon: { size: 20, contain: true }, asideIndex: 100,
    isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "terminal"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("n8n")
    const { list, provider } = serviceInstallationTable("n8n", "n8n", client, current, {
      switchVersion: (bin, interactive) => client.control("start", bin, interactive),
    })
    provider.keepColumns = true
    const navigation = versionTabs(true)
    const config = createConfig(current, list.saveWithRestart(client.saveConfig))
    const users = createUsers(current, config.externalChange)
    let scanned = false
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) {
        scanned = true
        navigation.scanned(list.selected())
      }
      return ok
    }
    const manager = createManager(current, () => list.installations().map(row => row.version),
      async () => list.refreshAfterChange(), async () => { if (!scanned) await scan() })
    async function openDashboard() {
      try {
        const url = await client.specific("webUrl", {})
        if (current() && url) await openUrl(url)
      } catch (error) { if (current()) fail(error) }
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} tools={() =>
          <If when={list.running()}><IconButton name="http" success size={20} id="n8n-dashboard" label={t("n8n.dashboard")}
            onPress={() => void openDashboard()} /></If>} /> },
      { id: "versions", title: () => t("versions"), page: manager.page },
      { id: "config", title: () => t("config"), page: config.page },
      { id: "users", title: () => userText("usersTab"), page: users.page },
      { id: "logs", title: () => t("n8n.log"), page: () => {
        const version = () => list.current()?.version || list.installations()[0]?.version || ""
        return <Each of={[version()]} key={v => v}>{v => {
          const kind = "start-out:" + v()
          return <LogView editorId="n8n-log" label={"n8n-" + v() + "-start-out.log"} missingFile={!v()}
            read={cursor => client.readLog(kind, cursor)} reveal={() => client.revealLog(kind)}
            clear={cursor => client.clearConfirmedLog(kind, cursor)} fail={fail} />
        }}</Each>
      } },
    ]
    return {
      page: () => <ModulePage id="n8n-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        fetching: list.serviceBusy,
        running: list.running,
        disabled: () => manager.active() || list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => manager.active() || list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || manager.inUse() || config.inUse() || users.inUse(), dirty: config.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose() { manager.dispose(); config.dispose(); users.dispose(); list.invalidate() },
    }
  })
}
