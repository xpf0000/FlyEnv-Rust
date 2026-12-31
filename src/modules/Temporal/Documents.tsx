import { effect, signal, View } from "nsh"
import type { ConfigFile, Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { configDialogTools, logOpenHint, missingConfigMessage } from "../../components/Conf/FileTools"
import { LogView } from "../../components/Log"
import { confirm, Segments } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { messageError as fail, messageSuccess } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations } from "./Wire"

const configs = [{ value: "server", title: "Server" }, { value: "ui", title: "UI" }]
const header = "h-[61.5px] px-3 shrink-0 justify-center border-b border-border"

export function createDocuments(client: ModuleClient<Installation, Operations>,
  selected: () => Installation | undefined, save: (text: string, revision: string) => Promise<ConfigFile>) {
  const documents = new Map<string, DocumentController>()
  const selection = () => {
    const installed = selected()
    return installed ? JSON.stringify([installed.bin, installed.version]) : ""
  }
  const documentFor = (key: string, target: string) => {
    const previous = documents.get(key)
    if (previous && (previous.dirty() || previous.saving())) return previous
    // A clean remount reads from the newly confirmed selection and owns its reply.
    const document = new DocumentController({
      read: () => client.readConfig(target), save, fail,
      missingMessage: missingConfigMessage,
      discard: () => confirm(t("reload"), t("discard")),
      saved: () => messageSuccess("success"),
    })
    documents.set(key, document)
    return document
  }
  function Config() {
    const selectedTarget = signal<"server" | "ui">("server")
    const entry = () => {
      const target = selectedTarget()
      const version = target === "server" ? selection() : ""
      return { target, key: target + version, missing: target === "server" && !version }
    }
    return <Each of={[entry()]} key={file => file.key}>{file => {
      const document = documentFor(file().key, file().target)
      return <Configuration onError={fail} monacoLayout onExported={() => messageSuccess("success")}
        editorId="temporal-config-editor" fileCard language="ini"
        documentation="https://docs.temporal.io/" document={document}
        missingFile={file().missing ? t("configNotFound") : undefined}
        tools={configDialogTools(client, "yaml", file().target)}
        header={<View class={header}>
          <Segments id="temporal-config-files" joined onCard value={selectedTarget()} items={configs}
            onChange={target => { if (target === "server" || target === "ui") selectedTarget.set(target) }} />
        </View>} />
    }}</Each>
  }
  function Logs() {
    const selectedKey = signal("")
    const entries = () => {
      const version = selection()
      const ui = [
        { key: "ui-out", kind: "ui-out" },
        { key: "ui-error", kind: "ui-error" },
      ]
      return version ? [
        { key: "server-out" + version, kind: "server-out" },
        { key: "server-error" + version, kind: "server-error" },
        ...ui,
      ] : ui
    }
    const entry = () => entries().find(file => file.key === selectedKey()) ?? entries()[0]
    effect(() => {
      const key = entry().key
      if (key !== selectedKey()) selectedKey.set(key)
    })
    return <Each of={[entry()]} key={file => file.key}>{file => {
      const kind = file().kind
      return <LogView presentation="file" monacoLayout revealHint={logOpenHint} editorId="temporal-log-editor" label={kind} fileCard
        header={<View class={header}>
          <Segments id="temporal-log-files" joined onCard value={entry().kind}
            items={entries().map(file => ({ value: file.kind, title: file.kind }))}
            onChange={kind => {
              const file = entries().find(item => item.kind === kind)
              if (file) selectedKey.set(file.key)
            }} />
        </View>}
        read={cursor => client.readLog(kind, cursor)} clear={cursor => client.clearConfirmedLog(kind, cursor)}
        reveal={() => client.revealLog(kind)} fail={fail} />
    }}</Each>
  }
  return {
    Config,
    Logs,
    busy: () => Array.from(documents.values()).some(document => document.saving()),
    dirty: () => Array.from(documents.values()).some(document => document.dirty()),
  }
}
