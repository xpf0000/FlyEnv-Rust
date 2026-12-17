// FlyEnv c39c72d plugins/llamacpp/render/logs/Index.vue.
import { batch, cleanup, effect, signal, View } from "nsh"
import type { Installation } from "../../../src/bridge"
import { ModuleClient } from "../../../src/bridge/ModuleClient"
import { LogView } from "../../../src/components/Log"
import { Segments } from "../../../src/components/UI"
import { fail } from "../../../src/core/Notification"
import { LlamaCppT as T } from "./lang"

type LogFile = { name: "stdout" | "stderr"; kind: string; path: string; exists: boolean }
type Operations = { listLogFiles: { args: { bin: string }; result: LogFile[] } }
const emptyLog = { kind: "", name: "" }

export function createLlamaLogs(currentBin: () => string) {
  const client = new ModuleClient<Installation, Operations>("llama-cpp")
  return function LlamaLogs() {
    const files = signal<LogFile[]>([])
    const selected = signal<LogFile | undefined>(undefined)
    let generation = 0

    effect(() => {
      const bin = currentBin()
      const request = ++generation
      batch(() => {
        selected.set(undefined)
        files.set([])
      })
      if (!bin) return
      void client.specific("listLogFiles", { bin }).catch(() => []).then(listed => {
        if (request !== generation) return
        batch(() => {
          files.set(listed)
          selected.set(listed.find(file => file.name === "stderr" && file.exists) ??
            listed.find(file => file.exists) ?? listed[0])
        })
      })
    })
    cleanup(() => { generation++ })

    function Header() {
      return <View class="h-[61px] shrink-0 px-3 flex-row items-center border-b border-border">
        <If when={files().length > 0}>
          <View class="h-full justify-center">
            <Segments id="llama-log-files" joined onCard value={selected()?.kind ?? ""}
              items={files().map(file => ({ value: file.kind, title: file.name }))}
              onChange={kind => selected.set(files().find(file => file.kind === kind))} />
          </View>
        </If>
      </View>
    }

    return <Each of={[selected() ?? emptyLog]} key={file => file.kind}>
      {entry => {
        const { kind, name } = entry()
        return <LogView editorId="llama-log-editor" label={name || T("logs")} header={<Header />}
          missingFile={!kind} read={cursor => client.readLog(kind, cursor)}
          reveal={() => client.revealLog(kind)}
          clear={cursor => client.clearConfirmedLog(kind, cursor)} fail={fail} />
      }}
    </Each>
  }
}
