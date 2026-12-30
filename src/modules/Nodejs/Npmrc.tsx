import { platform, signal, View } from "nsh"
import { BackendError } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { Configuration } from "../../components/Conf"
import { CommonFields } from "../../components/Conf/CommonFields"
import { confirm } from "../../components/UI"
import { registerMessages, t } from "../../lang"
import { names, choices, defaults, inspect, edit } from "./NpmMirrors"

registerMessages("npmrc", {
  source: ["Source", "registry"],
  missing: ["No config file found, please reselect the version", "未找到配置文件, 请重新选择版本"],
})

export function userConfiguration() {
  const client = new ModuleClient("node")
  const tools = client.configToolsFor("npmrc", platform.os === "macos")
  const reloadNeeded = signal(false)
  const document = new DocumentController({
    read: async () => {
      const file = await client.readConfig("npmrc")
      reloadNeeded.set(false)
      return file
    },
    save: client.saveConfig,
    discard: () => confirm(t("reload"), t("discard")),
    saved: () => { reloadNeeded.set(false); notify("success") },
    missingMessage: error => error instanceof BackendError && ["missing", "permission", "ownership"].includes(error.code)
      ? t("npmrc.missing") : undefined,
    fail: error => { reloadNeeded.set(true); fail(error) },
  })
  const page = () => <Configuration editorId="node-npmrc-editor" document={document} userFile={{reloadNeeded}}
    tools={{ ...tools, compareWithImported: platform.os === "macos",
      exportFile: (_, text) => tools.exportFile("apache.conf", text) }}
    common={setValid => <If when={!!document.file()} else={<View class="flex-1 min-h-0" />}>
      <CommonFields userFile document={document} setValid={setValid} names={names} defaults={defaults}
        choices={choices} inspect={inspect} edit={edit}
        hint={key => key === "registry" ? t("npmrc.source") :
          key === "electron_builder_binaries_mirror" ? "electron_mirror" : key} />
    </If>} />
  return {
    tabs: [{id: "npmrc", title: () => ".npmrc", page}],
    beforeCreation: true, dirty: document.dirty, pending: () => document.loading() || document.saving(),
  }
}
