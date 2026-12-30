import { languageProjectModule } from "../../components/LanguageProjects/Module"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { registerMessages, t } from "../../lang/index"

registerMessages("dotnet", {
  title: [".NET Projects", ".NET项目"],
  cleanup: [".NET was removed. Some files remain.", "已移除 .NET，仍有部分文件需要清理。"],
  bind: [".NET version", ".NET 版本"],
})

export function createDotNetModule(sessions: TerminalSessions, openLicense: () => void) {
  return languageProjectModule({
    typeFlag: "dotnet",
    moduleType: "language",
    label: { en: ".NET", zh: ".NET" },
    icon: "dotnet",
    asideIcon: { size: 28 },
    asideIndex: 19,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Windows"],
    capabilities: ["installations", "versions", "packageCatalog", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, windowsInstalled: true,
    title: () => t("dotnet.title"),
    runtimeLabel: () => t("dotnet.bind"),
    // DotNet/Index.vue adds VSCode after the common editor list.
    editor: "VSCode",
    catalogSessions: sessions,
    archiveHomepage: null,
    // A directory hint can label an issue, never authorize PATH or a project binding.
    issueVersion: ({ installDir }) => {
      const base = installDir.split(/[\\/]/).pop()
      return base && /^\d+\./.test(base) ? base : undefined
    },
  })
}
