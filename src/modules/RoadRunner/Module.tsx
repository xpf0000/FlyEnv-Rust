import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { Operations } from "./Wire"
import { launchPresets } from "./Project"
import { languageProjectModule } from "../../components/LanguageProjects/Module"
import { registerMessages, t } from "../../lang/index"

registerMessages("roadrunner", {
  title: ["RoadRunner Project", "RoadRunner 项目"],
  php: ["PHP Version", "PHP版本"],
  selectPhp: ["Select PHP Version", "请选择PHP版本"],
  config: ["Config File", "配置文件"],
  cleanup: ["RoadRunner was removed. Some files remain.", "已移除 RoadRunner，仍有部分文件需要清理。"],
})

export function createRoadRunnerModule(openLicense: () => void, php: () => Promise<Installation[]>) {
  const client = new ModuleClient<Installation, Operations>("roadrunner")
  return languageProjectModule({
    typeFlag: "roadrunner",
    moduleType: "language",
    label: { en: "RoadRunner", zh: "RoadRunner" },
    icon: "roadrunner",
    asideIcon: { size: 28, contain: true },
    asideIndex: 7,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Windows"],
    capabilities: ["installations", "versions", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, windowsInstalled: true,
    presets: launchPresets(query => client.specific("inspectProject", query),
      query => client.specific("createConfig", query), php,
      { title: () => t("roadrunner.php"), placeholder: () => t("roadrunner.selectPhp"), config: () => t("roadrunner.config") }),
    archiveHomepage: "https://github.com/roadrunner-server/roadrunner/releases",
    archivePrefix: "rr",
    archiveExecutable: "rr",
    title: () => t("roadrunner.title"),
    runtimeLabel: () => "RoadRunner",
  })
}
