import { languageProjectModule } from "../../components/LanguageProjects/Module"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { registerMessages, t } from "../../lang/index"

registerMessages("deno", {
  title: ["Deno Projects", "Deno项目"],
  cleanup: ["Deno was removed. Some files remain.", "已移除 Deno，仍有部分文件需要清理。"],
  bind: ["Deno version", "Deno 版本"],
})

export function createDenoModule(sessions: TerminalSessions, openLicense: () => void) {
  return languageProjectModule({
    typeFlag: "deno",
    moduleType: "language",
    label: { en: "Deno", zh: "Deno" },
    icon: "deno",
    asideIcon: { size: 23 },
    asideIndex: 19,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Windows"],
    capabilities: ["installations", "versions", "packageCatalog", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, windowsInstalled: true,
    title: () => t("deno.title"),
    runtimeLabel: () => t("deno.bind"),
    catalogSessions: sessions,
    managers: ["brew"],
    archiveHomepage: "https://github.com/denoland/deno/releases/",
  })
}
