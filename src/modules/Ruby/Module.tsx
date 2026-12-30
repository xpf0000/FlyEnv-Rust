import { languageProjectModule } from "../../components/LanguageProjects/Module"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { registerMessages, t } from "../../lang/index"

registerMessages("ruby", {
  title: ["Ruby Projects", "Ruby项目"],
  bind: ["Ruby version", "Ruby 版本"],
})

export function createRubyModule(sessions: TerminalSessions, openLicense: () => void) {
  return languageProjectModule({
    typeFlag: "ruby",
    moduleType: "language",
    label: { en: "Ruby", zh: "Ruby" },
    icon: "ruby",
    asideIcon: { size: 17 },
    asideIndex: 19,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Windows"],
    capabilities: ["installations", "packageCatalog", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, windowsInstalled: true,
    title: () => t("ruby.title"),
    runtimeLabel: () => t("ruby.bind"),
    catalogSessions: sessions,
    editor: "RubyMine",
    catalogHomepage: "https://github.com/oneclick/rubyinstaller2/releases",
  })
}
