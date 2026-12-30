import templates from "../../../contracts/python-templates.json"
import { languageCreation } from "../../components/ProjectCreation/Language"
import { languageProjectModule } from "../../components/LanguageProjects/Module"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { registerMessages, t } from "../../lang/index"

registerMessages("pythonProjects", {
  title: ["Python Projects", "Python项目"],
  bind: ["Python version", "Python 版本"],
})

export const createPythonTemplates = () => languageCreation("python", templates)
export function createPythonModule(sessions: TerminalSessions, openLicense: () => void,
  creation?: ReturnType<typeof createPythonTemplates>) {
  return languageProjectModule({
    typeFlag: "python",
    moduleType: "language",
    label: { en: "Python", zh: "Python" },
    icon: "python",
    asideIcon: { size: 19 },
    asideIndex: 20,
    isService: true,
    isTray: true,
    capabilities: ["installations", "packageCatalog", "projectServices", "config", "logs"],
  }, {
    openLicense, creation,
    title: () => t("pythonProjects.title"),
    editor: "PyCharm",
    runtimeLabel: () => t("pythonProjects.bind"),
    catalogSessions: sessions,
    portPresenceOnly: true,
  })
}
