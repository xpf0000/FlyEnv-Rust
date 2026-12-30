import { openUrl, platform, signal } from "nsh"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { Common } from "./Common"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import { confirm, IconButton } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { DocumentController } from "../../core/Module/DocumentController"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, messageError, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Installation } from "../../bridge"
import type { Operations } from "./Wire"

registerMessages("mailpit", { inbox: ["Open Mailpit inbox", "打开 Mailpit 收件箱"], log: ["Log", "日志"],
  exited: ["Mailpit stopped unexpectedly", "Mailpit 意外退出"],
  cleanup: ["Mailpit was removed. Some files remain.", "已移除 Mailpit，仍有部分文件需要清理。"],
  logChanged: ["Reload the Mailpit log before clearing it.", "请重新加载 Mailpit 日志后再清空。"],
  stopped: ["Start Mailpit to open the inbox.", "请先启动 Mailpit 再打开收件箱。"] })

export function createMailpitModule(sessions: TerminalSessions) {
  return lazyService({
    typeFlag: "mailpit", moduleType: "emailServer", label: {en: "Mailpit", zh: "Mailpit"},
    icon: "mailpit", asideIndex: 13, isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs", "versions", "packageCatalog"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("mailpit")
    const table = serviceInstallationTable("mailpit", "Mailpit", client, current, {
      selectFirst: true, bindRowStop: true, onError: messageError,
      switchVersion: (bin, interactive) => client.control("start", bin, interactive),
    })
    const { list, provider } = table
    provider.keepColumns = true
    // A failed command is already reported by the table. Several monitors can
    // await the same poll, so report an unexpected exit once per running PID.
    const exited = signal<number | null>(null)
    const refresh = list.refreshStatus
    list.refreshStatus = async () => {
      const before = list.service()
      if (!await refresh() || !current()) return false
      const after = list.service()
      if (before?.state === "running" && after?.state === "error" && after.error &&
          before.generation === after.generation && exited() !== after.generation && !list.serviceBusy()) {
        exited.set(after.generation)
        messageError(after.error, "mailpit.exited")
      }
      return true
    }
    if (provider.service) {
      const status = provider.service.status
      provider.service.status = () => {
        const row = status()
        return row?.state === "error" && list.service()?.generation === exited() ? { ...row, error: null } : row
      }
    }
    const navigation = versionTabs(true)
    const { source, removal } = managedArchiveSource("mailpit", "Mailpit", client, table, { current })
    const Removal = removal.view
    const catalogs = new PackageSources(platform.os, platform.os === "macos", client, ["brew"])
    const operations = new CatalogOperations(sessions, catalogs, {
      module: "mailpit", label: "Mailpit", inlineBrew: true, installed: list.refreshAfterChange,
    })
    const versions = {
      catalogs, operations, static: platform.os === "macos" ? source : undefined,
      homepage: { label: "Mailpit", url: "https://github.com/axllent/mailpit/releases" },
    }
    const document = new DocumentController({
      read: client.readConfig, save: list.saveWithRestart(client.saveConfig), fail,
      discard: () => confirm(t("reload"), t("discard")), saved: file => notify("saved", file.path),
    })
    const member = () => {
      const state = list.service()
      return state?.state === "running" && !state.error && list.installations().some(i => i.bin === state.bin)
    }
    const openInbox = async () => {
      try {
        const before = list.service()
        if (!before?.pid || !member() || list.serviceBusy()) return
        const url = await client.specific("webUrl", {})
        if (!current()) return
        if (!url) throw new Error(t("mailpit.stopped"))
        if (!await list.refreshStatus()) return
        const after = list.service()
        if (current() && member() && !list.serviceBusy() && before.pid === after?.pid &&
          before.generation === after.generation) await openUrl(url)
      } catch (error) { if (current()) fail(error) }
    }
    const tabs = [
      {id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} onNavigate={navigation.choose} showServiceStatus={false} tools={() =>
          <If when={member()}><IconButton success size={20} name="http" id="mailpit-open-inbox" label={t("mailpit.inbox")}
            onPress={() => void openInbox()} /></If>} />},
      {id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><Removal /></>},
      {id: "config", title: () => t("config"), page: () =>
        <Configuration editorId="mailpit-config-editor" language="conf" document={document} tools={client.configTools}
          documentation="https://mailpit.axllent.org/docs/configuration/runtime-options/"
          common={setValid => <Common document={document} setValid={setValid} />}
          check={{disabled: () => !list.selected() || list.serviceBusy(), run: () => void list.serviceAction("check")}} />},
      {id: "logs", title: () => t("mailpit.log"), page: () =>
        <LogView editorId="mailpit-log" label="Mailpit" read={cursor => client.readLog("server", cursor)}
          reveal={() => client.revealLog("server")} clear={(cursor) => {
            if (!cursor) throw new Error(t("mailpit.logChanged"))
            return client.clearLog("server", cursor.id)
          }} fail={fail} />},
    ]
    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="mailpit-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {fetching: list.serviceBusy, running: list.running, disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService},
      groupControl: list.groupControl, startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse, tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || document.saving() || operations.pending() ||
        sessions.owns("mailpit") || source.busy() || source.active(),
      dirty: document.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => {
        operations.dispose()
        catalogs.dispose()
        removal.close()
        source.dispose()
        list.invalidate()
      },
    }
  })
}
