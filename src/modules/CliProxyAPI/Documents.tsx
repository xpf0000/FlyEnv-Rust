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

export function createDocuments(client: ModuleClient<Installation, Operations>,
  selected: () => Installation | undefined, save: (text: string, revision: string) => Promise<ConfigFile>) {
  function editor(target: "config" | "env", language: string, link: string) {
    const tools = client.configToolsFor(target)
    const reloadNeeded = signal(false)
    let document: DocumentController | undefined
    function Page() {
      if (!document || (!document.dirty() && !document.saving() && !document.loading())) {
        reloadNeeded.set(false)
        document = new DocumentController({
          read: () => client.readConfig(target), save,
          fail: error => { reloadNeeded.set(true); fail(error) },
          discard: () => confirm(t("reload"), t("discard")),
          saved: file => { reloadNeeded.set(false); notify("saved", file.path) },
        })
      }
      return <Configuration editorId={"cliproxyapi-" + target + "-editor"} fileCard language={language}
        documentation={"https://help.router-for.me/configuration/" + link}
        document={document} tools={tools} reloadNeeded={reloadNeeded} />
    }
    return { Page, busy: () => !!document?.saving(), dirty: () => !!document?.dirty() }
  }
  const config = editor("config", "yaml", "basic.html")
  const env = editor("env", "ini", "storage/git.html")
  function Logs() {
    const stream = signal("start-out")
    const items = [
      { value: "start-out", title: t("cliproxyapi.log") },
      { value: "start-error", title: t("errorLog") },
    ]
    const key = () => JSON.stringify([selected()?.bin, selected()?.version, stream()])
    return <Each of={[key()]} key={identity => identity}>{() => {
      const kind = stream()
      return <LogView editorId="cliproxyapi-log-editor" label={kind} missingFile={!selected()?.version}
        header={<View class="h-[61.5px] px-5 shrink-0 justify-center border-b border-border">
          <Segments id="cliproxyapi-stream" joined onCard value={stream()} items={items} onChange={stream.set} />
        </View>}
        read={cursor => client.readLog(kind, cursor)} clear={cursor => client.clearConfirmedLog(kind, cursor)}
        reveal={() => client.revealLog(kind)} fail={fail} />
    }}</Each>
  }
  return {
    Config: config.Page, Env: env.Page, Logs,
    busy: () => config.busy() || env.busy(),
    dirty: () => config.dirty() || env.dirty(),
  }
}
