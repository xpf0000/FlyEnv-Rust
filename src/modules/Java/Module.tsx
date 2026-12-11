import { languageProjectModule } from "../../components/LanguageProjects/Module"
import { registerMessages, t } from "../../lang"

registerMessages("javaProjects", {
  title: ["Java Projects", "Java 项目"],
  bind: ["Java version", "Java 版本"],
})

export function createJavaModule() {
  return languageProjectModule({
    typeFlag: "java",
    moduleType: "language",
    label: { en: "Java", zh: "Java" },
    icon: "java",
    asideIndex: 18,
    isService: true,
    isTray: true,
    capabilities: ["installations", "projectServices", "config", "logs"],
  }, {
    title: () => t("javaProjects.title"),
    runtimeLabel: () => t("javaProjects.bind"),
  })
}
