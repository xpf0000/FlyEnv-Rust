import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { createManagedTask } from "../../components/Terminal/ManagedTask"
import type { Operations } from "./Wire"
import { signal } from "nsh"
import ModulePage from "../../components/ModulePage/Index"
import { lazyModule } from "../../core/Module/LazyService"
import { createConfig } from "./Config"
import { label } from "./lang"
import { Service } from "./Service"
import { createState } from "./State"

export function createOpenClawModule() {
  return lazyModule({
    typeFlag: "openclaw", moduleType: "ai", label: { en: "OpenClaw", zh: "OpenClaw" },
    icon: "openclaw", asideIcon: { size: 20, contain: true }, asideIndex: 2,
    isService: false, asideSwitch: true, isTray: false, platforms: ["macOS"],
    capabilities: ["terminal", "config"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("openclaw")
    const task = createManagedTask("openclaw", current, () => "OpenClaw", "openclaw-task", "openclaw-terminal")
    const state = createState(current, client, task)
    const config = createConfig(state)
    const tab = signal("service")
    const tabs = [
      { id: "service", title: () => label("base.service"), page: () => <Service state={state} /> },
      { id: "config", title: () => label("base.configFile"), page: config.page },
    ]
    return {
      page: () => <ModulePage id="openclaw-tabs" tabs={tabs} selected={tab()} onChange={tab.set} />,
      service: state.service,
      initialize: () => state.refresh(false),
      dirty: config.dirty,
      inUse: () => state.busy() || config.busy(),
      dispose: () => state.task.dispose(),
    }
  })
}
