import { Configuration as ConfigEditor } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { DocumentController } from "../../core/Module/DocumentController"
import { nginx } from "./Api"
import { t } from "../../lang/index"
import { notify } from "../../core/Notification"
import { fail, selected, saveWithRestart, serviceAction, serviceBusy, serviceFailure } from "./Store"
import { confirm } from "../../components/UI/index"
import { CommonFields } from "./CommonFields"

const document = new DocumentController({
  read: nginx.readConfig,
  save: saveWithRestart(nginx.saveConfig),
  discard: () => confirm(t("reload"), t("discard")),
  saved: (file) => notify("saved", file.path),
  fail,
})
export const dirty = document.dirty

export function Configuration() {
  if (document.file() && !document.dirty()) void document.load()
  return (
    <ConfigEditor
      document={document}
      tools={{ ...nginx.configTools, reloadDefault: nginx.configTools.defaults }}
      editorId="nginx-config-editor"
      language="nginx"
      common={(setValid) => <CommonFields document={document} setValid={setValid} />}
      check={{
        disabled: () => !selected() || serviceBusy(),
        run: () => void serviceAction("check"),
      }}
    />
  )
}

export function Logs(p: { kind: "access" | "error" }) {
  const kind = p.kind
  return (
    <LogView
      editorId={"nginx-" + p.kind + "-log"}
      label={t(p.kind === "access" ? "accessPath" : "errorPath")}
      read={(cursor) => nginx.readLog(kind, cursor)}
      reveal={() => nginx.revealLog(kind)}
      clear={(cursor) => nginx.clearConfirmedLog(kind, cursor)}
      onCleared={() => notify("success")}
      fail={serviceFailure}
    />
  )
}
