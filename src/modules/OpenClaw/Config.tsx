import { signal } from "nsh"
import { BackendError } from "../../bridge"
import { Configuration } from "../../components/Conf"
import { confirm } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import { label } from "./lang"
import type { OpenClawState } from "./State"

export function createConfig(state: OpenClawState) {
  const { client, config } = state
  function target() {
    const file = config()
    return file ? JSON.stringify([file.index, file.path]) : ""
  }
  const reloadNeeded = signal(false)
  const document = new DocumentController({
    read: async () => {
      const file = await client.readConfig(target())
      reloadNeeded.set(false)
      return file
    },
    save: client.saveConfig,
    discard: () => confirm(t("reload"), t("discard")),
    missingMessage: error => error instanceof BackendError && error.code === "missing"
      ? label("base.configNotFound") : undefined,
    saved: () => { reloadNeeded.set(false); notify("success") },
    fail: error => { reloadNeeded.set(true); fail(error) },
  })
  const page = () => <Configuration editorId="openclaw-config-editor" document={document}
    language="json" tools={client.configToolsFor(target())} userFile={{ reloadNeeded }} />
  return { page, dirty: document.dirty, busy: () => document.loading() || document.saving() }
}
