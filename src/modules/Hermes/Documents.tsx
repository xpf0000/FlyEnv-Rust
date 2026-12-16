import { cleanup, signal, untracked, View } from "nsh"
import { BackendError } from "../../bridge"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { confirm, Segments } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { HermesState } from "./State"
import type { ConfigPath } from "./Wire"
import { label } from "./lang"

const identity = (row: ConfigPath) => JSON.stringify([row.index, row.path])
export function createDocuments(state: HermesState) {
  const { client, files } = state
  const chosen = signal("")
  const log = signal("")
  const selected = () => files().find(row => row.name === chosen()) ?? files()[0]
  const documents = new Map<string, ReturnType<typeof create>>()
  function create(target: string) {
    const reloadNeeded = signal(false)
    const document = new DocumentController({
      read: async () => {
        const next = await client.readConfig(target)
        reloadNeeded.set(false)
        return next
      },
      save: client.saveConfig,
      discard: () => confirm(t("reload"), t("discard")),
      missingMessage: e => e instanceof BackendError && ["missing", "permission", "ownership"].includes(e.code)
        ? label("missingFile") : undefined,
      saved: () => { reloadNeeded.set(false); notify("success") },
      fail: e => { reloadNeeded.set(true); fail(e) },
    })
    return { document, reloadNeeded }
  }
  function Config() {
    return <Each of={selected() ? [selected()] : []} key={identity}>{entry => {
      const row = entry()
      const target = identity(row)
      const editor = documents.get(target) ?? create(target)
      documents.set(target, editor)
      return <Configuration editorId="hermes-config-editor" document={editor.document}
        tools={client.configToolsFor(target)} userFile={{ reloadNeeded: editor.reloadNeeded }}
        language={row.name === ".env" ? "ini" : row.name.endsWith(".md") ? "markdown" : "yaml"}
        header={<View class="h-[61px] shrink-0 px-3 justify-center border-b border-border">
          <Segments id="hermes-files" joined onCard value={row.name} onChange={chosen.set}
            items={files().map(file => ({ value: file.name, title: file.name }))} />
        </View>} />
    }}</Each>
  }
  function Logs() {
    const names = signal<string[]>([])
    const ready = signal(false)
    let active = true
    cleanup(() => { active = false })
    untracked(() => void client.specific("logFiles", {}).then(rows => {
      if (!active) return
      names.set(rows)
      if (!rows.includes(log())) log.set(rows[0] ?? "")
    }).catch(e => { if (active) fail(e) }).finally(() => ready.set(true)))
    return <Each of={ready() ? [log()] : []} key={id => id}>{entry => {
      const file = entry()
      return <LogView editorId="hermes-log-editor" label={file || label("base.log")}
        header={<View class="h-[61px] shrink-0 px-3 justify-center border-b border-border">
          <If when={!!names().length}><Segments id="hermes-logs" joined onCard value={log()} onChange={log.set}
            items={names().map(value => ({ value, title: value.replace(".log", "") }))} /></If>
        </View>}
        missingFile={!file} read={cursor => client.readLog(file, cursor)} reveal={() => client.revealLog(file)}
        clear={cursor => client.clearConfirmedLog(file, cursor)} fail={fail} />
    }}</Each>
  }
  return { Config, Logs,
    dirty: () => [...documents.values()].some(item => item.document.dirty()),
    busy: () => [...documents.values()].some(item => item.document.saving() || item.document.loading()),
  }
}
