import { Image, openUrl, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import ServiceManager from "../../components/ServiceManager/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import { button, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { lazyService } from "../../core/Module/LazyService"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, messageError, notify } from "../../core/Notification"
import { t } from "../../lang"
import { createDataDirectory } from "./DataDirectory"
import { createDocuments, homepage } from "./Documents"
import "./Messages"
import type { Operations } from "./Wire"

export function createRustFSModule() {
  return lazyService({
    typeFlag: "rustfs", moduleType: "objectStorage",
    label: { en: "RustFS", zh: "RustFS" }, icon: "rustfs",
    asideIcon: { size: 30, contain: true }, asideIndex: 5, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("rustfs")
    const table = serviceInstallationTable("rustfs", "RustFS", client, current, {
      switchVersion: bin => client.control("start", bin), bindRowStop: true, selectFirst: true, onError: messageError,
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
        messageError(after.error, "rustfs.exited")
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
    const { source, removal } = managedArchiveSource("rustfs", "RustFS", client, table)
    const RemovalPrompt = removal.view
    const versions = { static: source, homepage: { label: "RustFS", url: homepage } }
    const files = createDocuments(client, list.current, list.saveWithRestart(client.saveConfig))
    const { view: DataDirectory, busy: directoryBusy } = createDataDirectory(client, current, list.selected)

    const opening = signal(false)
    const hasRunningRow = () => {
      const service = provider.service?.status()
      return service?.state === "running" && list.installations().some(item => item.bin === service.bin)
    }
    const openWeb = async () => {
      const before = list.service()
      if (!before?.pid || !hasRunningRow() || list.serviceBusy() || opening()) return
      opening.set(true)
      try {
        const url = await client.specific("webUrl", {})
        if (!current() || !(await list.refreshStatus())) return
        const after = list.service()
        if (!current() || !hasRunningRow() || after?.bin !== before.bin || after.pid !== before.pid ||
          after.generation !== before.generation) return
        if (url) await openUrl(url)
        else notify("rustfs.consoleDisabled")
      } catch (error) {
        if (current()) fail(error)
      } finally {
        if (current()) opening.set(false)
      }
    }
    const tabs = [
      { id: "service", title: () => t("service"), page: () =>
        <ServiceManager provider={provider} showServiceStatus={false} onNavigate={navigation.choose}
          emptyState={() => <View class="h-[60px] items-center justify-center">
            <Text class="text-sm text-muted-foreground">{t("rustfs.empty")}</Text>
          </View>}
          tools={() => <>
            <If when={hasRunningRow()}>
              <Button testID="rustfs-web" class={button + " ml-1 h-[26px] w-9 shrink-0"}
                accessibilityLabel={t("rustfs.openWeb")} disabled={opening()} onPress={() => void openWeb()}
                tooltip={<Tip text={t("rustfs.openWeb")} />}>
                <Image src={icon("http")} class="ml-[10px] size-5 tint-[#01cc74]" />
              </Button>
            </If>
            <DataDirectory />
          </>} /> },
      { id: "versions", title: () => t("versions"), page: () =>
        <><VersionManager provider={versions} /><RemovalPrompt /></> },
      { id: "config", title: () => t("config"), page: files.Config },
      { id: "logs", title: () => t("accessLog"), page: () => <files.Logs kind="start-out" /> },
      { id: "error-log", title: () => t("errorLog"), page: () => <files.Logs kind="start-error" /> },
    ]

    const scan = async () => {
      const ok = await list.scan(false)
      if (ok && current()) navigation.scanned(list.selected())
      return ok
    }
    return {
      page: () => <ModulePage id="rustfs-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
      service: {
        running: list.running,
        disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
        disabledReason: () => list.serviceBusy() ? "busy" : !list.installations().length ? "rustfs.installVersion"
          : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
        toggle: list.toggleService,
      },
      groupControl: list.groupControl,
      startupTargets: serviceTargets(list, scan),
      initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
      monitor: list.serviceInUse,
      tick: () => { void list.refreshStatus() },
      inUse: () => list.serviceInUse() || files.busy() || source.busy() || source.active() || opening() || directoryBusy(),
      dirty: files.dirty,
      refreshInstalled: () => { void list.refreshAfterChange() },
      dispose: () => { removal.close(); source.dispose(); list.invalidate() },
    }
  })
}
