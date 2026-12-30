import { languageProjectModule } from "../../components/LanguageProjects/Module"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { registerMessages, t } from "../../lang/index"

registerMessages("erlang", {
  title: ["Erlang Project", "Erlang 项目"],
  bind: ["Erlang version", "Erlang 版本"],
})

export function createErlangModule(sessions: TerminalSessions, openLicense: () => void) {
  const metadata = {
    typeFlag: "erlang",
    moduleType: "language",
    label: { en: "Erlang", zh: "Erlang" },
    icon: "erlang_logo",
    asideIcon: { size: 19, contain: true },
    asideIndex: 19,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Windows"],
    capabilities: ["installations", "packageCatalog", "projectServices", "config", "logs", "terminal"],
  } as const
  return languageProjectModule(metadata, {
    openLicense, windowsInstalled: true,
    title: () => t("erlang.title"),
    runtimeLabel: () => t("erlang.bind"),
    catalogSessions: sessions,
    portPresenceOnly: true,
    catalogHomepage: "https://github.com/erlang/otp/releases/",
  })
}
