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

const configs = ["config.xml", "users.xml"] as const
const streams = ["server", "error", "start-out", "start-error", "ch-ui-start-out", "ch-ui-start-error"] as const
const header = "h-[61.5px] px-5 shrink-0 justify-center border-b border-border"

export function createDocuments(client: ModuleClient<Installation, Operations>,
  save: (text: string, revision: string) => Promise<ConfigFile>) {
  const documents = configs.map(name => new DocumentController({
    read: () => client.readConfig(name), save, fail,
    discard: () => confirm(t("reload"), t("discard")),
    saved: file => notify("saved", file.path),
  }))
  function Config() {
    const selected = signal(0)
    return <Each of={[selected()]} key={index => index}>{index =>
      <Configuration editorId="clickhouse-config-editor" language="xml" document={documents[index()]}
        tools={client.configToolsFor(configs[index()])}
        header={<View class={header}>
          <Segments id="clickhouse-config-files" joined onCard value={configs[selected()]}
            items={configs.map(name => ({ value: name, title: name }))}
            onChange={name => { if (name === configs[0] || name === configs[1]) selected.set(configs.indexOf(name)) }} />
        </View>} />
    }</Each>
  }
  function Logs() {
    const selected = signal<string>(streams[0])
    return <Each of={[selected()]} key={id => id}>{id => {
      const name = id()
      return <LogView editorId="clickhouse-log-editor" label={name}
        header={<View class={header}>
          <Segments id="clickhouse-log-files" joined onCard value={selected()}
            items={streams.map(name => ({ value: name, title: name }))} onChange={selected.set} />
        </View>}
        read={cursor => client.readLog(name, cursor)} clear={cursor => client.clearConfirmedLog(name, cursor)}
        reveal={() => client.revealLog(name)} fail={fail} />
    }}</Each>
  }
  return { Config, Logs, busy: () => documents.some(d => d.saving()), dirty: () => documents.some(d => d.dirty()) }
}
