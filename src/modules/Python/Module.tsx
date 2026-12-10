import { languageProjectModule } from "../../components/LanguageProjects/Module"
import { registerMessages, t } from "../../lang/index"

registerMessages("pythonProjects", {
  title: ["Python Projects", "Python 项目"],
  bind: ["Python version", "Python 版本"],
})

export function createPythonModule() {
  return languageProjectModule({
    typeFlag: "python",
    moduleType: "language",
    label: { en: "Python", zh: "Python" },
    icon: "python",
    asideIndex: 20,
    isService: true,
    isTray: true,
    capabilities: ["installations", "projectServices", "config", "logs"],
  }, {
    title: () => t("pythonProjects.title"),
    runtimeLabel: () => t("pythonProjects.bind"),
  })
}
