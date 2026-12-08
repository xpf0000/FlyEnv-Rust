import { Configuration as ConfigEditor } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { DocumentController } from "../../core/Module/DocumentController"
import { type ConfigFile, type LogChunk } from "../../bridge"
import { nginx } from "./Api"
import { t } from "../../lang/index"
import { notify } from "../../core/Notification"
import { fail, selected, serviceAction, serviceBusy } from "./Store"
import { confirm } from "../../components/UI/index"
import { CommonFields } from "./CommonFields"

const document = new DocumentController({
  read: () => nginx<ConfigFile>("configRead"),
  save: (text, revision) => nginx<ConfigFile>("configSave", { text, revision }),
  discard: () => confirm(t("reload"), t("discard")),
  saved: (file) => notify("saved", file.path),
  fail,
})
export const dirty = document.dirty

export function Configuration() {
  return (
    <ConfigEditor
      document={document}
      editorId="nginx-config-editor"
      language="nginx"
      common={() => <CommonFields document={document} />}
      check={{
        disabled: () => !selected() || serviceBusy(),
        run: () => void serviceAction("check"),
      }}
    />
  )
}

export function Logs(p: { kind: "access" | "error" }) {
  return (
    <LogView
      editorId={"nginx-" + p.kind + "-log"}
      label={t(p.kind === "access" ? "accessPath" : "errorPath")}
      read={(cursor) => nginx<LogChunk>("logs", { kind: p.kind, cursor })}
      clear={() => nginx("logClear", { kind: p.kind })}
      fail={fail}
    />
  )
}
