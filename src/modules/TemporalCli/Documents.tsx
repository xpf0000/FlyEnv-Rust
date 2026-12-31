import type { ConfigFile, Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { configDialogTools, logOpenHint, missingConfigMessage } from "../../components/Conf/FileTools"
import { LogView } from "../../components/Log"
import { confirm } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { messageError as fail, messageSuccess } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations } from "./Wire"

export function createDocuments(client: ModuleClient<Installation, Operations>,
  selected: () => Installation | undefined, save: (text: string, revision: string) => Promise<ConfigFile>) {
  const documents = new Map<string, DocumentController>()
  const selection = () => {
    const installed = selected()
    return installed ? JSON.stringify([installed.bin, installed.version]) : ""
  }
  const documentFor = (key: string) => {
    const previous = documents.get(key)
    if (previous && (previous.dirty() || previous.saving())) return previous
    // A clean remount reads from the newly confirmed selection and owns its reply.
    const document = new DocumentController({
      read: client.readConfig, save, fail,
      missingMessage: missingConfigMessage,
      discard: () => confirm(t("reload"), t("discard")),
      saved: () => messageSuccess("success"),
    })
    documents.set(key, document)
    return document
  }
  function Config() {
    return <Each of={[selection()]} key={key => key}>{key => {
      const document = documentFor(key())
      return <Configuration onError={fail} monacoLayout onExported={() => messageSuccess("success")}
        editorId="temporal-cli-config-editor" fileCard language="ini"
        documentation="https://docs.temporal.io/cli" document={document}
        missingFile={key() ? undefined : t("configNotFound")} tools={configDialogTools(client, "conf")} />
    }}</Each>
  }
  function Logs() {
    return <Each of={[selection()]} key={key => key}>{key =>
      <LogView presentation="file" monacoLayout revealHint={logOpenHint} editorId="temporal-cli-log-editor" label="start-out" fileCard missingFile={!key()}
        read={cursor => client.readLog("start-out", cursor)}
        clear={cursor => client.clearConfirmedLog("start-out", cursor)}
        reveal={() => client.revealLog("start-out")} fail={fail} />
    }</Each>
  }
  return {
    Config,
    Logs,
    busy: () => Array.from(documents.values()).some(document => document.saving()),
    dirty: () => Array.from(documents.values()).some(document => document.dirty()),
  }
}
