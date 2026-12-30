import { Image, openUrl, Text } from "nsh"
import { Button, Tooltip } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { button } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { managedServicePages } from "../../components/VersionManager/ManagedService"
import { lazyService } from "../../core/Module/LazyService"
import { messageError } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { createDocuments } from "./Documents"
import type { Operations } from "./Wire"

registerMessages("zincsearch", {
  cleanup: ["ZincSearch was removed. Some files remain.", "已移除 ZincSearch，仍有部分文件需要清理。"],
  openWeb: ["Open ZincSearch UI", "打开 ZincSearch UI"],
})

export function createZincSearchModule() {
  return lazyService({
    loadingReason: "sidebarSwitch.loading",
    sidebarColors: true,
    typeFlag: "zincsearch", moduleType: "searchEngine",
    label: { en: "ZincSearch", zh: "ZincSearch" }, icon: "zincsearch",
    asideIcon: { size: 20, expandedEndPadding: 10 }, asideIndex: 4, isService: true, isTray: true, platforms: ["macOS"],
    capabilities: ["installations", "service", "config", "logs", "versions"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("zincsearch")
    const pages = managedServicePages(client, current, {
      module: "zincsearch", unrecognizedCandidate: false, label: "ZincSearch", homepage: "https://github.com/zincsearch/zincsearch/releases",
    })
    const { list, lifecycle } = pages
    const files = createDocuments(client, list.current, list.saveWithRestart(client.saveConfig))

    const hasRunningRow = () => {
      const service = list.service()
      return !list.changingService() && service?.state === "running" &&
        list.installations().some(item => item.bin === service.bin)
    }
    const openWeb = async () => {
      const before = list.service()
      if (!before?.pid || !hasRunningRow() || list.serviceBusy()) return
      try {
        const url = await client.specific("webUrl", {})
        if (!url || !current() || !(await list.refreshStatus())) return
        const after = list.service()
        if (current() && hasRunningRow() && after?.bin === before.bin && after.pid === before.pid &&
            after.generation === before.generation) {
          await openUrl(url).catch(() => undefined)
        }
      } catch (error) {
        if (current()) messageError(error)
      }
    }

    const tabs = [
      pages.serviceTab(() => <If when={hasRunningRow()}>
        <Button testID="zincsearch-web" class={button + " ml-1 h-[26px] w-9"}
          accessibilityLabel={t("zincsearch.openWeb")} onPress={() => void openWeb()}
          tooltip={<Tooltip placement="bottom" delay={600} class="rounded bg-foreground px-3 py-1.5">
            <Text class="text-xs text-card">ZincSearch UI</Text>
          </Tooltip>}>
          <Image src={icon("http")} class="ml-[10px] size-5 tint-[#01cc74]" />
        </Button>
      </If>),
      pages.versionTab,
      { id: "config", title: () => t("config"), page: () => { list.beginConfigEditor(); return files.Config() } },
      { id: "logs", title: () => t("managedService.log"), page: () => <files.Logs kind="start-out" /> },
      { id: "error-log", title: () => t("errorLog"), page: () => <files.Logs kind="start-error" /> },
    ]

    return {
      ...lifecycle,
      page: pages.page(tabs),
      inUse: () => lifecycle.inUse() || files.busy(),
      dirty: files.dirty,
    }
  })
}
