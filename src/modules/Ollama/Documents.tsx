import { Common } from "./Config"
import { signal } from "nsh"
import type { ConfigFile, Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { confirm } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations } from "./Wire"

export function createDocuments(client: ModuleClient<Installation, Operations>,
  selected: () => Installation | undefined, save: (text: string, revision: string) => Promise<ConfigFile>) {
  const reloadNeeded = signal(false)
  let config: DocumentController | undefined
  const tools = client.configToolsFor("config")

  function Config() {
    if (!config || (!config.dirty() && !config.saving() && !config.loading())) {
      reloadNeeded.set(false)
      config = new DocumentController({
        read: () => client.readConfig("config"),
        save, fail: error => { reloadNeeded.set(true); fail(error) },
        discard: () => confirm(t("reload"), t("discard")),
        saved: file => { reloadNeeded.set(false); notify("saved", file.path) },
      })
    }
    const document = config
    return <Configuration editorId="ollama-config-editor" fileCard reloadNeeded={reloadNeeded} language="ini"
      common={setValid => <Common document={document} setValid={setValid} />} document={document} tools={tools} />
  }

  function Logs() {
    const selection = () => {
      const installation = selected()
      return installation ? JSON.stringify([installation.bin, installation.version]) : ""
    }
    return <Each of={[selection()]} key={identity => identity}>{identity =>
      <LogView editorId="ollama-log-editor" label={t("ollama.log")}
        fileCard missingFile={!identity()} read={cursor => client.readLog("start-error", cursor)}
        clear={cursor => client.clearConfirmedLog("start-error", cursor)} reveal={() => client.revealLog("start-error")} fail={fail} />
    }</Each>
  }

  return {
    Config,
    Logs,
    busy: () => config?.saving() ?? false,
    dirty: () => config?.dirty() ?? false,
  }
}
