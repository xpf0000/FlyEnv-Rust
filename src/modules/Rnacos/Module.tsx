import { openUrl, platform, signal, View } from "nsh"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { lazyService } from "../../core/Module/LazyService"
import type { Installation } from "../../bridge"
import { configDialogTools, logOpenHint, missingConfigMessage } from "../../components/Conf/FileTools"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { DocumentController } from "../../core/Module/DocumentController"
import { confirm, Segments } from "../../components/UI"
import { PanelButton } from "../../components/UI/PanelButton"
import { managedServicePages } from "../../components/VersionManager/ManagedService"
import { messageError as fail, messageSuccess } from "../../core/Notification"
import { locale, registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("rnacos", {
  out: ["Log", "日志"],
  error: ["Error Log", "错误日志"],
  console: ["Open R-Nacos console", "打开 R-Nacos 控制台"],
  cleanup: ["R-Nacos was removed. Some files remain.", "已移除 R-Nacos，仍有部分文件需要清理。"],
})

export function createRnacosModule(sessions: TerminalSessions) {
  return lazyService({
    loadingReason: "sidebarSwitch.loading", sidebarColors: true,
    typeFlag: "rnacos", moduleType: "serviceGovernance", label: { en: "R-Nacos", zh: "R-Nacos" },
    icon: "rnacos", asideIcon: { size: 28, contain: true, expandedEndPadding: 10 },
    asideIndex: 4, isService: true, isTray: true, platforms: ["macOS", "Linux", "Windows"],
    capabilities: ["installations", "service", "config", "logs", "versions",
      ...(platform.os !== "windows" ? ["packageCatalog" as const] : []),
      ...(platform.os !== "windows" ? ["terminal" as const] : []),
    ],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("rnacos")
    const pages = managedServicePages(client, current, {
      silentExitName: "R-Nacos",
      module: "rnacos", unrecognizedCandidate: true, label: "R-Nacos",
      windowsExecutable: "rnacos.exe",
      homepage: platform.os === "linux" ? undefined : "https://github.com/r-nacos/r-nacos/releases",
      brew: { sessions, tap: "r-nacos/r-nacos", requireTap: true },
    })
    const { list, lifecycle } = pages
    const member = () => {
      const status = list.service()
      return !list.changingService() && status?.state === "running" && !status.error && status.bin &&
        list.installations().some(item => item.bin === status.bin) ? status.bin : ""
    }
    const openConsole = async () => {
      const bin = member()
      const before = list.service()
      if (!bin || !before?.pid || list.serviceBusy()) return
      const url = await client.specific("consoleUrl", { bin })
      if (!current() || !(await list.refreshStatus())) return
      const after = list.service()
      if (current() && !list.serviceBusy() && member() === bin &&
        after?.generation === before.generation && after.pid === before.pid) await openUrl(url)
    }
    const Tools = () => <If when={!!member()}>
      <PanelButton id="rnacos-web" label={t("rnacos.console")}
        onPress={() => void openConsole().catch(fail)} />
    </If>
    let draft: DocumentController | undefined
    function Config() {
      list.beginConfigEditor()
      const language = locale() === "zh-CN" ? "zh" : "en"
      if (!draft || (!draft.dirty() && !draft.saving() && !draft.loading())) {
        draft = new DocumentController({
          read: () => client.readConfig(language), missingMessage: missingConfigMessage,
          save: list.saveWithRestart(client.saveConfig), fail,
          discard: () => confirm(t("reload"), t("discard")), saved: () => messageSuccess("success"),
        })
      }
      return <Configuration onError={fail} monacoLayout onExported={() => messageSuccess("success")}
        editorId="rnacos-config-editor" fileCard language="ini" document={draft}
        documentation="https://r-nacos.github.io/docs/env_config/" tools={configDialogTools(client, "env", language)} />
    }
    function Logs() {
      const stream = signal("out")
      return <Each of={[stream()]} key={channel => JSON.stringify([channel, list.current()?.bin, list.current()?.version])}>
        {channel => {
          const kind = channel()
          return <LogView presentation="file" monacoLayout revealHint={logOpenHint} fileCard missingFile={!list.current()}
            editorId={"rnacos-" + kind + "-log"} label={t("rnacos." + kind)}
            header={<View class="h-[61.5px] px-3 shrink-0 justify-center border-b border-border">
              <Segments id="rnacos-log-stream" joined onCard value={stream()} onChange={stream.set}
                items={["out", "error"].map(value => ({ value, title: t("rnacos." + value) }))} />
            </View>}
            read={cursor => client.readLog(kind, cursor)} reveal={() => client.revealLog(kind)}
            clear={cursor => client.clearConfirmedLog(kind, cursor)} fail={fail} />
        }}
      </Each>
    }
    const tabs = [
      pages.serviceTab(Tools), pages.versionTab,
      { id: "config", title: () => t("config"), page: Config },
      { id: "logs", title: () => t("rnacos.out"), page: Logs },
    ]
    return {
      ...lifecycle,
      page: pages.page(tabs),
      inUse: () => lifecycle.inUse() || !!draft?.saving(),
      dirty: () => !!draft?.dirty(),
    }
  })
}
