import { languageProjectModule } from "../../components/LanguageProjects/Module"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { registerMessages, t } from "../../lang/index"

registerMessages("perl", {
  title: ["Perl Projects", "Perl项目"],
  bind: ["Perl version", "Perl 版本"],
})

export function createPerlModule(sessions: TerminalSessions, openLicense: () => void) {
  return languageProjectModule({
    typeFlag: "perl",
    moduleType: "language",
    label: { en: "Perl", zh: "Perl" },
    icon: "perl",
    asideIcon: { size: 29 },
    asideIndex: 19,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Windows"],
    capabilities: ["installations", "packageCatalog", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, windowsInstalled: true,
    title: () => t("perl.title"),
    runtimeLabel: () => t("perl.bind"),
    catalogSessions: sessions,
    portPresenceOnly: true,
    catalogHomepage: "https://github.com/StrawberryPerl/Perl-Dist-Strawberry/releases",
  })
}
