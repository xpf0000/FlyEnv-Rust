import { signal, View } from "nsh"
import type { ConfigFile, Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { confirm, Segments } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations } from "./Wire"

const defaultLog = "neo4j.log"
const logs = ["start-out", "start-error", defaultLog, "debug.log"].map(value => ({ value, title: value }))
const logHeader = "px-3 shrink-0 justify-center border-b border-border"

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
    const document = new DocumentController({
      read: client.readConfig, save, fail,
      discard: () => confirm(t("reload"), t("discard")),
      saved: file => notify("saved", file.path),
    })
    documents.set(key, document)
    return document
  }
  function Config() {
    return <Each of={[selection()]} key={key => key}>{key => {
      const document = documentFor(key())
      return <Configuration editorId="neo4j-config-editor" fileCard language="ini"
        documentation="https://neo4j.com/docs/operations-manual/current/configuration/"
        document={document} missingFile={key() ? undefined : t("neo4j.configNotFound")}
        tools={client.configToolsFor("config")} />
    }}</Each>
  }
  function LogFiles(p: { available: boolean }) {
    const selectedLog = signal(defaultLog)
    return <Each of={[selectedLog()]} key={kind => kind}>{entry => {
      const kind = entry()
      return <LogView editorId="neo4j-log-editor" label={kind} fileCard missingFile={!p.available}
        header={<View class={logHeader + (p.available ? " h-[61.5px]" : " h-[53.5px]")}>
          <If when={p.available}>
            <Segments id="neo4j-log-files" joined onCard value={selectedLog()} items={logs}
              onChange={next => { if (logs.some(file => file.value === next)) selectedLog.set(next) }} />
          </If>
        </View>}
        read={cursor => client.readLog(kind, cursor)}
        clear={cursor => client.clearConfirmedLog(kind, cursor)}
        reveal={() => client.revealLog(kind)} fail={fail} />
    }}</Each>
  }
  function Logs() {
    return <Each of={[selection()]} key={key => key}>{key => <LogFiles available={!!key()} />}</Each>
  }
  return {
    Config,
    Logs,
    busy: () => Array.from(documents.values()).some(document => document.saving()),
    dirty: () => Array.from(documents.values()).some(document => document.dirty()),
  }
}
