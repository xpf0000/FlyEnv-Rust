import type { ConfigFile, Installation } from "../../bridge"
import { configDialogTools, logOpenHint, missingConfigMessage } from "../../components/Conf/FileTools"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { confirm } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { messageError as fail, messageSuccess } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations } from "./Wire"

export function createDocuments(client: ModuleClient<Installation, Operations>,
  selected: () => Installation | undefined, save: (text: string, revision: string) => Promise<ConfigFile>) {
  let config: DocumentController | undefined
  const tools = configDialogTools(client, "env", "config")

  function Config() {
    if (!config || (!config.dirty() && !config.saving() && !config.loading())) {
      config = new DocumentController({
        read: () => client.readConfig("config"), missingMessage: missingConfigMessage,
        save, fail,
        discard: () => confirm(t("reload"), t("discard")),
        saved: () => messageSuccess("success"),
      })
    }
    const document = config
    return <Configuration onError={fail} searchRefresh={false} monacoLayout onExported={() => messageSuccess("success")}
        editorId="zincsearch-config-editor" fileCard language="ini"
      documentation="https://zincsearch-docs.zinc.dev/quickstart/" document={document} tools={tools} />
  }

  function Logs(p: { kind: "start-out" | "start-error" }) {
    const selection = () => {
      const installation = selected()
      return installation ? JSON.stringify([installation.bin, installation.version]) : ""
    }
    return <Each of={[selection()]} key={identity => identity}>{identity =>
      <LogView presentation="file" monacoLayout revealHint={logOpenHint} editorId="zincsearch-log-editor" label={t(p.kind === "start-out" ? "managedService.log" : "errorLog")}
        fileCard missingFile={!identity()} read={cursor => client.readLog(p.kind, cursor)}
        clear={cursor => client.clearConfirmedLog(p.kind, cursor)} reveal={() => client.revealLog(p.kind)} fail={fail} />
    }</Each>
  }

  return {
    Config,
    Logs,
    busy: () => config?.saving() ?? false,
    dirty: () => config?.dirty() ?? false,
  }
}
