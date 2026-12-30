import { signal } from "nsh"
import type { AppModules, ModuleDefinition } from "../../core/AppModules"
import Setup from "./Index"

export function createSetupModule(registry: () => AppModules): ModuleDefinition {
  const tab = signal("base")
  return {
    typeFlag: "settings",
    moduleType: "settings",
    label: { en: "Settings", zh: "设置" },
    icon: "setup",
    asideIndex: 0,
    isService: false,
    selectSection: section => {
      if (section === "base" || section === "module" || section === "editor" || section === "licenses" || section === "about" || section === "plugins") {
        tab.set(section)
      }
    },
    hideTerminalShortcut: () => tab() === "base",
    page: () => Setup({ modules: registry(), tab }),
  }
}
