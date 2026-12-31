import { PanelButton } from "../../components/UI/PanelButton"
import { openUrl, platform } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { managedServicePages } from "../../components/VersionManager/ManagedService"
import { lazyService } from "../../core/Module/LazyService"
import { messageError as fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { createDocuments } from "./Documents"
import type { Operations } from "./Wire"

registerMessages("temporal-cli", {
  openWeb: ["Open Temporal CLI Web UI", "打开 Temporal CLI Web UI"],
  cleanup: ["Temporal CLI was removed. Some files remain.", "已移除 Temporal CLI，仍有部分文件需要清理。"],
})

export function createTemporalCliModule() {
  return lazyService({
    loadingReason: "sidebarSwitch.loading", sidebarColors: true,
    typeFlag: "temporal-cli", moduleType: "serviceGovernance",
    label: { en: "Temporal CLI", zh: "Temporal CLI" }, icon: "temporal",
    asideIcon: { size: 18, contain: true, expandedEndPadding: 10 }, asideIndex: 51, isService: true, isTray: true, platforms: ["macOS", "Linux", "Windows"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("temporal-cli")
    const pages = managedServicePages(client, current, {
      silentExitName: "Temporal CLI",
      module: "temporal-cli", label: "Temporal CLI", unrecognizedCandidate: true,
      executable: "temporal", packagePrefix: "temporal", releaseLabel: "Temporal-CLI",
      windowsExecutable: "temporal.exe",
      homepage: platform.os === "linux" ? undefined : "https://github.com/temporalio/cli/releases",
    })
    const { list, lifecycle } = pages
    const selected = () => list.current()
    const files = createDocuments(client, selected, list.saveWithRestart(client.saveConfig))
    const hasRunningRow = () => !list.changingService() && list.running() &&
      list.installations().some(item => item.bin === list.service()?.bin)
    const openWeb = async () => {
      const before = list.service()
      if (!before?.pid || before.state !== "running") return
      try {
        const url = await client.specific("webUrl", {})
        if (!url || !current() || !(await list.refreshStatus())) return
        const after = list.service()
        if (current() && after?.state === "running" && after.pid === before.pid &&
          after.generation === before.generation) {
          // The original CLI link retains its normal state if the system declines the URL.
          await openUrl(url).catch(() => undefined)
        }
      } catch (error) {
        if (current()) fail(error)
      }
    }
    const tabs = [
      pages.serviceTab(() => <If when={hasRunningRow()}>
        <PanelButton id="temporal-cli-web" class="ml-[11px]" label={t("temporal-cli.openWeb")}
          onPress={() => void openWeb()} />
      </If>),
      pages.versionTab,
      { id: "config", title: () => t("config"), page: () => {
        list.beginConfigEditor()
        return <files.Config />
      } },
      { id: "logs", title: () => t("managedService.log"), page: files.Logs },
    ]
    return {
      ...lifecycle,
      page: pages.page(tabs),
      inUse: () => lifecycle.inUse() || files.busy(),
      dirty: files.dirty,
    }
  })
}
