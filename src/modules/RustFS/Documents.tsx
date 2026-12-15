import type { ConfigFile, Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { confirm } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import { Common } from "./Common"
import type { Operations } from "./Wire"

export const homepage = "https://github.com/rustfs/rustfs"

export function createDocuments(client: ModuleClient<Installation, Operations>,
  selected: () => Installation | undefined, save: (text: string, revision: string) => Promise<ConfigFile>) {
  const tools = client.configToolsFor("config")
  const document = new DocumentController({
    read: () => client.readConfig("config"), save, fail,
    discard: () => confirm(t("reload"), t("discard")),
    saved: file => notify("saved", file.path),
  })

  function Config() {
    // The shared single-file variant hides Load Default and keeps the standard Code/Common toolbar.
    return <Configuration editorId="rustfs-config-editor" fileCard language="ini"
      documentation={homepage} document={document} tools={tools} userFile={{ reloadNeeded: () => false }}
      common={() => <Common document={document} />} />
  }

  function Logs(p: { kind: "start-out" | "start-error" }) {
    const selection = () => {
      const installation = selected()
      return installation ? JSON.stringify([installation.bin, installation.version, p.kind]) : ""
    }
    return <Each of={[selection()]} key={identity => identity}>{identity =>
      <LogView editorId="rustfs-log-editor" label={t(p.kind === "start-out" ? "accessLog" : "errorLog")}
        fileCard missingFile={!identity()} read={cursor => client.readLog(p.kind, cursor)}
        clear={cursor => client.clearConfirmedLog(p.kind, cursor)} reveal={() => client.revealLog(p.kind)} fail={fail} />
    }</Each>
  }

  return { Config, Logs, busy: document.saving, dirty: document.dirty }
}
