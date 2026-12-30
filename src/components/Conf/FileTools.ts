import { BackendError } from "../../bridge"
import { registerMessages, t } from "../../lang"
import type { ModuleClient } from "../../bridge/ModuleClient"

// Original conf.json tooltips are independent of accessible button names.
registerMessages("fileTools", {
  code: ["Raw File", "配置文件"],
  common: ["Common Settings", "常用设置"],
  open: ["Open File", "在文件夹中显示文件"],
  save: ["Save File Ctrl + s", "保存文件 Ctrl + s"],
  loadDefault: ["Load Default File", "加载默认配置"],
  loadCustom: ["Load Custom File", "加载自定义配置"],
  saveCustom: ["Save As Custom File", "另存为"],
  openLog: ["Open", "打开"],
})

export const logOpenHint = () => t("fileTools.openLog")

export function missingConfigMessage(error: unknown) {
  return error instanceof BackendError && error.code === "missing" ? t("configNotFound") : undefined
}

// Conf/setup.ts supplies the same suggested name for every file. AppKit
// adds "-custom" to the stem, then applies the page's independent filter.
export function configDialogTools(
  client: Pick<ModuleClient, "configTools" | "configToolsFor">,
  extension: string,
  target?: string,
) {
  const dialog = client.configToolsFor(target ?? "", true)
  const tools = target === undefined ? client.configTools : dialog
  return {
    ...tools,
    hint: (action: string) => t("fileTools." + action),
    compareWithImported: true,
    defaultAvailable: async () => (await tools.defaults()) !== null,
    importFile: dialog.importFile,
    exportFile: (_name: string, text: string) => dialog.exportFile("apache.conf", text, extension),
  }
}
