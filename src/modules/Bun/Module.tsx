import { languageProjectModule } from "../../components/LanguageProjects/Module"
import { registerMessages, t } from "../../lang/index"

registerMessages("bun", {
  title: ["Bun Projects", "Bun项目"],
  cleanup: ["Bun was removed. Some files remain.", "已移除 Bun，仍有部分文件需要清理。"],
  bind: ["Bun version", "Bun 版本"],
})

export function createBunModule(openLicense: () => void) {
  return languageProjectModule({
    typeFlag: "bun",
    moduleType: "language",
    label: { en: "Bun", zh: "Bun" },
    icon: "bun",
    asideIcon: { size: 25, originalColors: true },
    asideIndex: 19,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Windows"],
    capabilities: ["installations", "versions", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, windowsInstalled: true,
    title: () => t("bun.title"),
    runtimeLabel: () => t("bun.bind"),
    archiveHomepage: "https://github.com/oven-sh/bun/releases/",
  })
}
