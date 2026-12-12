import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { languageProjectModule } from "../../components/LanguageProjects/Module"
import { registerMessages, t } from "../../lang/index"
import { PackageDrawer } from "./Package"

registerMessages("nodeProjects", {
  title: ["Node.js Projects", "Node.js 项目"],
  bind: ["Node version", "Node 版本"],
})

export function createNodeModule(sessions: TerminalSessions, openLicense: () => void) {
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
    openLicense,
    title: () => t("nodeProjects.title"),
    runtimeLabel: () => t("nodeProjects.bind"),
    rowAction: {
      id: "package", title: "package.json", icon: "nodejs",
      render: (id, close) => <PackageDrawer id={id} sessions={sessions} dismiss={close} />,
    },
    inUse: () => sessions.owns("node"),
  })
}
