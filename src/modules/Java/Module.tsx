import { languageProjectModule } from "../../components/LanguageProjects/Module"
import { registerMessages, t } from "../../lang"

registerMessages("javaProjects", {
  title: ["Java Projects", "Java 项目"],
  bind: ["Java version", "Java 版本"],
})

type Additional = NonNullable<Parameters<typeof languageProjectModule>[1]["additional"]>

export function createJavaModule(additional: Additional, openLicense: () => void) {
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
    openLicense,
    title: () => t("javaProjects.title"),
    editor: "IntelliJ",
    runtimeLabel: () => t("javaProjects.bind"),
    additional,
  })
}
