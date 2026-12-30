import templates from "../../../contracts/golang-templates.json"
import { languageCreation } from "../../components/ProjectCreation/Language"
import { platform } from "nsh"
import { languageProjectModule } from "../../components/LanguageProjects/Module"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { gvmTab } from "./Gvm"
import { goStaticSource } from "./Static"
import { registerMessages, t } from "../../lang/index"

registerMessages("golang", {
  cleanup: ["Go was removed. Some files remain.", "已移除 Go，仍有部分文件需要清理。"],
})

registerMessages("goProjects", {
  title: ["Go Projects", "Go项目"],
  bind: ["Go version", "Go 版本"],
})

export const createGoTemplates = () => languageCreation("golang", templates)
export function createGoModule(sessions: TerminalSessions, openLicense: () => void,
  creation?: ReturnType<typeof createGoTemplates>) {
  return languageProjectModule({
    typeFlag: "golang",
    moduleType: "language",
    label: { en: "Go", zh: "Go" },
    icon: "golang",
    asideIcon: { size: 29, contain: true },
    asideIndex: 19,
    isService: true,
    isTray: true,
    capabilities: ["installations", "versions", "packageCatalog", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, creation,
    title: () => t("goProjects.title"),
    editor: "GoLand",
    runtimeLabel: () => t("goProjects.bind"),
    catalogSessions: sessions,
    portPresenceOnly: true,
    catalogHomepage: "https://go.dev/dl/",
    ...(platform.os === "macos" ? {
      archiveHomepage: "https://go.dev/dl/",
      archivePrefix: "go",
      archiveExecutable: "bin/go",
    } : { staticSource: goStaticSource }),
    additional: platform.os === "windows" ? undefined : (refresh, current) => gvmTab(current, refresh),
  })
}
