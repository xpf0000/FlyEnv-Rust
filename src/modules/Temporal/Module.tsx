import { PanelButton } from "../../components/UI/PanelButton"
import { openUrl, platform, signal } from "nsh"
import { BackendError, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { managedServicePages } from "../../components/VersionManager/ManagedService"
import { lazyService } from "../../core/Module/LazyService"
import { messageError as fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { createDocuments } from "./Documents"
import type { Operations } from "./Wire"

registerMessages("temporal", {
  openWeb: ["Open Temporal Web UI", "打开 Temporal Web UI"],
  downloadFileFail: ["Download file failed!", "文件下载失败"],
  cleanup: ["Temporal was removed. Some files remain.", "已移除 Temporal，仍有部分文件需要清理。"],
})

export function createTemporalModule() {
  return lazyService({
    loadingReason: "sidebarSwitch.loading", sidebarColors: true,
    typeFlag: "temporal", moduleType: "serviceGovernance",
    label: { en: "Temporal", zh: "Temporal" }, icon: "temporal",
    asideIcon: { size: 18, contain: true, expandedEndPadding: 10 }, asideIndex: 50, isService: true, isTray: true, platforms: ["macOS", "Linux", "Windows"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("temporal")
    const pages = managedServicePages(client, current, {
      silentExitName: "Temporal",
      module: "temporal", label: "Temporal", unrecognizedCandidate: true,
      executable: "temporal-server", packagePrefix: "temporal-server",
      windowsExecutable: "temporal-server.exe",
      homepage: platform.os === "linux" ? undefined : "https://github.com/temporalio/temporal/releases",
    })
    const { list, lifecycle } = pages
    const selected = () => list.current()
    const files = createDocuments(client, selected, list.saveWithRestart(client.saveConfig))

    // The module owns this request while its service page may be unmounted.
    const uiState = signal<"idle" | "loading" | "error">("idle")
    const opening = () => uiState() === "loading"
    const hasRunningRow = () => !list.changingService() && list.running() &&
      list.installations().some(item => item.bin === list.service()?.bin)
    const openWeb = async () => {
      const before = list.service()
      if (opening() || list.serviceBusy() || !before?.pid || before.state !== "running") return
      uiState.set("loading")
      let url: string | undefined
      try {
        url = await client.specific("openPanel", {})
        if (current() && await list.refreshStatus()) {
          const after = list.service()
          if (current() && after?.state === "running" && after.pid === before.pid &&
            after.generation === before.generation) await openUrl(url)
        }
        uiState.set("idle")
      } catch (error) {
        uiState.set("error")
        if (!current()) return
        // Only the missing UI's latest-release lookup returns network here.
        // Installation, local validation and browser failures keep their details.
        if (!url && error instanceof BackendError && error.code === "network")
          fail("", "temporal.downloadFileFail")
        else fail(error)
      }
    }
    const tabs = [
      pages.serviceTab(() => <If when={hasRunningRow()}>
        <PanelButton id="temporal-web" class="ml-2" label={t("temporal.openWeb")}
          opening={opening()} failed={uiState() === "error"} disabled={list.serviceBusy()}
          onPress={() => void openWeb()} />
      </If>),
      pages.versionTab,
      { id: "config", title: () => t("config"), clipShadow: true, page: () => {
        list.beginConfigEditor()
        return <files.Config />
      } },
      { id: "logs", title: () => t("managedService.log"), page: files.Logs },
    ]
    return {
      ...lifecycle,
      page: pages.page(tabs),
      inUse: () => lifecycle.inUse() || files.busy() || opening(),
      dirty: files.dirty,
    }
  })
}
