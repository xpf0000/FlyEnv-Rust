import { platform } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { lazyService } from "../../core/Module/LazyService"
import type { Installation } from "../../bridge"
import { configDialogTools, logOpenHint, missingConfigMessage } from "../../components/Conf/FileTools"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { DocumentController } from "../../core/Module/DocumentController"
import { confirm } from "../../components/UI"
import { managedServicePages } from "../../components/VersionManager/ManagedService"
import { messageError as fail, messageSuccess } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("etcd", {
  out: ["Log", "日志"], error: ["Error Log", "错误日志"],
  cleanup: ["Etcd was removed. Some files remain.", "已移除 Etcd，仍有部分文件需要清理。"],
})

export function createEtcdModule(sessions: TerminalSessions) {
  return lazyService({
    loadingReason: "sidebarSwitch.loading", sidebarColors: true,
    typeFlag: "etcd", moduleType: "serviceGovernance", label: { en: "Etcd", zh: "Etcd" },
    asideLabel: { en: "etcd", zh: "etcd" },
    icon: "etcd", asideIcon: { size: 18, contain: true, expandedEndPadding: 10 },
    asideIndex: 3, isService: true, isTray: true, platforms: ["macOS", "Linux", "Windows"],
    capabilities: ["installations", "service", "check", "config", "logs", "versions",
      ...(platform.os !== "windows" ? ["packageCatalog" as const] : []),
      ...(platform.os !== "windows" ? ["terminal" as const] : []),
    ],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("etcd")
    const pages = managedServicePages(client, current, {
      silentExitName: "Etcd",
      module: "etcd", unrecognizedCandidate: true, label: "etcd",
      windowsExecutable: "etcd.exe",
      homepage: platform.os === "linux" ? undefined : "https://github.com/etcd-io/etcd/releases",
      brew: { sessions },
    })
    const { list, lifecycle } = pages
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
      return <Configuration onError={fail} monacoLayout onExported={() => messageSuccess("success")}
        editorId="etcd-config-editor" fileCard language="ini" document={draft}
        tools={configDialogTools(client, "conf")} />
    }
    const logs = (["out", "error"] as const).map(channel => ({
      id: channel, title: () => t("etcd." + channel), page: () =>
        <Each of={[list.current()]} key={row => JSON.stringify([row?.version, row?.bin])}>
          {row => {
            const item = row()
            const kind = item ? channel + ":" + item.version + ":" + item.bin : ""
            return <LogView presentation="file" monacoLayout revealHint={logOpenHint} fileCard missingFile={!kind}
              editorId={"etcd-" + channel + "-log"} label={t("etcd." + channel)}
              read={cursor => client.readLog(kind, cursor)} reveal={() => client.revealLog(kind)}
              clear={cursor => client.clearConfirmedLog(kind, cursor)} fail={fail} />
          }}
        </Each>,
    }))
    const tabs = [
      pages.serviceTab(), pages.versionTab,
      { id: "config", title: () => t("config"), page: Config },
      ...logs,
    ]
    return {
      ...lifecycle,
      page: pages.page(tabs),
      inUse: () => lifecycle.inUse() || !!draft?.saving(),
      dirty: () => !!draft?.dirty(),
    }
  })
}
