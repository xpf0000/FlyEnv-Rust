import type { Installation } from "../../bridge"
import { configDialogTools, logOpenHint, missingConfigMessage } from "../../components/Conf/FileTools"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { confirm } from "../../components/UI"
import { managedServicePages } from "../../components/VersionManager/ManagedService"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyService } from "../../core/Module/LazyService"
import { messageError as fail, messageSuccess } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("typesense", {
  cleanup: ["Typesense was removed. Some files remain.", "已移除 Typesense，仍有部分文件需要清理。"],
})

// Imports and exports must preserve the private key in the live document.
const maskKeys = (text: string) => text.replace(/^([^\S\r\n]*api-key[^\S\r\n]*=)[^\r\n]*/gim, "$1 <stored-api-key>")

export function createTypesenseModule(sessions: TerminalSessions) {
  return lazyService({
    loadingReason: "sidebarSwitch.loading",
    sidebarColors: true,
    typeFlag: "typesense", moduleType: "searchEngine", label: { en: "Typesense", zh: "Typesense" },
    icon: "typesense", asideIcon: { size: 28, contain: true, expandedEndPadding: 10 }, asideIndex: 3,
    isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs", "versions", "packageCatalog", "terminal"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("typesense")
    const pages = managedServicePages(client, current, {
      module: "typesense", unrecognizedCandidate: true, label: "Typesense", executable: "typesense-server", homepage: "https://typesense.org/downloads",
      brew: { sessions, tap: "typesense/tap", tapCommand: "typesense/homebrew-tap", tapAttempted: attempted => client.specific("brewInitiated", { attempted }) },
    })
    const { list, lifecycle } = pages
    const dialogs = configDialogTools(client, "conf")
    const tools = {
      ...dialogs,
      importFile: async () => {
        const text = await dialogs.importFile()
        return text === null ? null : maskKeys(text)
      },
      exportFile: (name: string, text: string) => dialogs.exportFile(name, maskKeys(text)),
    }
    let draft: DocumentController | undefined
    function Config() {
      list.beginConfigEditor()
      if (!draft || (!draft.dirty() && !draft.saving() && !draft.loading())) {
        draft = new DocumentController({
          read: client.readConfig, missingMessage: missingConfigMessage,
          save: list.saveWithRestart(client.saveConfig), fail,
          discard: () => confirm(t("reload"), t("discard")), saved: () => messageSuccess("success"),
        })
      }
      return <Configuration onError={fail} searchRefresh={false} monacoLayout onExported={() => messageSuccess("success")}
        editorId="typesense-config-editor" fileCard language="ini" document={draft} tools={tools} />
    }
    const tabs = [
      pages.serviceTab(), pages.versionTab,
      { id: "config", title: () => t("config"), page: Config },
      { id: "logs", title: () => t("managedService.log"), page: () =>
        <LogView presentation="file" monacoLayout revealHint={logOpenHint} editorId="typesense-server-log" label={t("managedService.log")} fileCard
          read={cursor => client.readLog("server", cursor)} reveal={() => client.revealLog("server")}
          clear={cursor => client.clearConfirmedLog("server", cursor)} fail={fail} /> },
    ]
    return {
      ...lifecycle,
      page: pages.page(tabs),
      inUse: () => lifecycle.inUse() || !!draft?.saving(),
      dirty: () => !!draft?.dirty(),
    }
  })
}
