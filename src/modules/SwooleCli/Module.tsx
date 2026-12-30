import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { Operations } from "./Wire"
import { launchPresets } from "./Project"
import { languageProjectModule } from "../../components/LanguageProjects/Module"
import { registerMessages, t } from "../../lang/index"

registerMessages("swoole-cli", {
  title: ["Swoole CLI Project", "Swoole CLI 项目"],
  bind: ["Swoole CLI", "Swoole CLI"],
  cleanup: ["Swoole CLI was removed. Some files remain.", "已移除 Swoole CLI，仍有部分文件需要清理。"],
})

export function createSwooleCliModule(openLicense: () => void) {
  const client = new ModuleClient<Installation, Operations>("swoole-cli")
  return languageProjectModule({
    typeFlag: "swoole-cli",
    moduleType: "language",
    label: { en: "Swoole CLI", zh: "Swoole CLI" },
    icon: "swoole_cli",
    asideIcon: { size: 26 },
    asideIndex: 8,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Windows"],
    capabilities: ["installations", "versions", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, windowsInstalled: true,
    presets: launchPresets(query => client.specific("inspectProject", query)),
    archiveHomepage: "https://github.com/swoole/swoole-cli/releases",
    title: () => t("swoole-cli.title"),
    runtimeLabel: () => t("swoole-cli.bind"),
  })
}
