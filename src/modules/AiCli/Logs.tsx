import { cleanup, signal, untracked, View } from "nsh"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { LogView } from "../../components/Log"
import { Segments } from "../../components/UI"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("aiLog", { title: ["Log", "日志"] })

export function kimiLogs(client: ModuleClient<Installation, Operations>) {
  const selected = signal("")
  function page() {
    const files = signal<string[]>([])
    const loaded = signal(false)
    let active = true
    cleanup(() => { active = false })
    untracked(() => {
      void client.specific("logFiles", {}).then(names => {
        if (!active) return
        files.set(names)
        if (!names.includes(selected())) selected.set(names[0] ?? "")
      }).catch(error => { if (active) fail(error) })
        .finally(() => { if (active) loaded.set(true) })
    })
    function Header() {
      return <View class="h-[61px] shrink-0 px-3 flex-row items-center border-b border-border">
        <If when={files().length}>
          <View class="flex-row items-center shrink">
            <Segments id="ai-log-files" joined onCard value={selected()} onChange={selected.set}
              items={files().map(value => ({ value, title: value.replace(".log", "") }))} />
          </View>
        </If>
      </View>
    }
    return <Each of={loaded() ? [selected()] : []} key={name => name}>{entry => {
      const file = entry()
      return <LogView editorId="kimi-log-editor" label={file || t("aiLog.title")} header={<Header />}
        missingFile={!file} read={cursor => client.readLog(file, cursor)} reveal={() => client.revealLog(file)}
        clear={cursor => client.clearConfirmedLog(file, cursor)} fail={fail} />
    }}</Each>
  }
  return { id: "logs", title: () => t("aiLog.title"), page }
}
