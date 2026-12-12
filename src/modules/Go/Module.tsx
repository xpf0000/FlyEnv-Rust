import { platform } from "nsh"
import { languageProjectModule } from "../../components/LanguageProjects/Module"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { gvmTab } from "./Gvm"
import { goStaticSource } from "./Static"
import { registerMessages, t } from "../../lang/index"

registerMessages("goProjects", {
  title: ["Go Projects", "Go 项目"],
  bind: ["Go version", "Go 版本"],
})

export function createGoModule(sessions: TerminalSessions, openLicense: () => void) {
  return languageProjectModule({
    typeFlag: "golang",
    moduleType: "language",
    label: { en: "Go", zh: "Go" },
    icon: "golang",
    asideIndex: 19,
    isService: true,
    isTray: true,
    capabilities: ["installations", "versions", "packageCatalog", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense,
    title: () => t("goProjects.title"),
    editor: "GoLand",
    runtimeLabel: () => t("goProjects.bind"),
    catalogSessions: sessions,
    staticSource: goStaticSource,
    additional: platform.os === "windows" ? undefined : refresh => gvmTab(sessions, refresh),
  })
}
