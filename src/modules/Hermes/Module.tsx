import { signal } from "nsh"
import ModulePage from "../../components/ModulePage/Index"
import { lazyModule } from "../../core/Module/LazyService"
import { createDocuments } from "./Documents"
import { label } from "./lang"
import { Service } from "./Service"
import { createSessions } from "./Sessions"
import { Skills } from "./Skills"
import { createSkills } from "./SkillState"
import { createState } from "./State"

export function createHermesModule() {
  return lazyModule({
    typeFlag: "hermes", moduleType: "ai", label: { en: "Hermes", zh: "Hermes" },
    icon: "hermes", asideIcon: { size: 20, contain: true }, asideIndex: 101,
    isService: false, asideSwitch: true, isTray: false, platforms: ["macOS"],
    capabilities: ["terminal", "config", "logs"],
  }, current => {
    const state = createState(current)
    const docs = createDocuments(state)
    const sessions = createSessions(state)
    const skills = createSkills(state)
    const tab = signal("service")
    const tabs = [
      { id: "service", title: () => label("base.service"), page: () => <Service state={state} /> },
      { id: "config", title: () => label("base.configFile"), page: docs.Config },
      { id: "logs", title: () => label("base.log"), page: docs.Logs },
      { id: "skills", title: () => label("common.category.skills"), page: () => <Skills model={skills} /> },
      { id: "sessions", title: () => label("common.session.list"), page: sessions.page },
    ]
    return {
      page: () => <ModulePage id="hermes-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      service: state.service,
      initialize: () => state.refresh(false),
      dirty: () => docs.dirty() || skills.dirty(),
      inUse: () => state.loading() || state.task.active() || docs.busy() || sessions.loading() || skills.inUse(),
      dispose: () => state.task.dispose(),
    }
  })
}
