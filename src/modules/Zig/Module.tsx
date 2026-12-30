import { languageProjectModule } from "../../components/LanguageProjects/Module"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { registerMessages, t } from "../../lang/index"

registerMessages("zig", {
  title: ["Zig Projects", "Zig项目"],
  cleanup: ["Zig was removed. Some files remain.", "已移除 Zig，仍有部分文件需要清理。"],
  bind: ["Zig version", "Zig 版本"],
})

export function createZigModule(sessions: TerminalSessions, openLicense: () => void) {
  return languageProjectModule({
    typeFlag: "zig",
    moduleType: "language",
    label: { en: "Zig", zh: "Zig" },
    icon: "zig",
    asideIcon: { size: 19, contain: true },
    asideIndex: 19,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Windows"],
    capabilities: ["installations", "versions", "packageCatalog", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, windowsInstalled: true,
    title: () => t("zig.title"),
    runtimeLabel: () => t("zig.bind"),
    catalogSessions: sessions,
    portPresenceOnly: true,
    archiveHomepage: "https://ziglang.org/download/",
  })
}
