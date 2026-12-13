import { platform } from "nsh"
import { userConfiguration } from "./Npmrc"
import templates from "../../../contracts/node-templates.json"
import { languageCreation } from "../../components/ProjectCreation/Language"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { languageProjectModule } from "../../components/LanguageProjects/Module"
import { registerMessages, t } from "../../lang/index"
import { PackageDrawer } from "./Package"

registerMessages("nodeProjects", {
  title: ["Node Projects", "Node项目"],
  bind: ["Node version", "Node 版本"],
})

export const createNodeTemplates = () => languageCreation("node", templates)
export function createNodeModule(sessions: TerminalSessions, openLicense: () => void,
  creation?: ReturnType<typeof createNodeTemplates>) {
  return languageProjectModule({
    typeFlag: "node",
    moduleType: "language",
    label: { en: "NodeJS", zh: "NodeJS" },
    icon: "nodejs",
    asideIndex: 17,
    isService: true,
    isTray: true,
    capabilities: ["installations", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, creation,
    additional: platform.os === "macos" ? userConfiguration : undefined,
    title: () => t("nodeProjects.title"),
    runtimeLabel: () => t("nodeProjects.bind"),
    rowAction: {
      id: "package", title: "package.json", icon: "nodejs",
      render: (id, close) => <PackageDrawer id={id} sessions={sessions} dismiss={close} />,
    },
    inUse: () => sessions.owns("node"),
  })
}
