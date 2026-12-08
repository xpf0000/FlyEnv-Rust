import type { ModuleDefinition } from "../../core/AppModules"
import Setup from "./Index"

export const setupModule: ModuleDefinition = {
  typeFlag: "settings",
  moduleType: "settings",
  label: { en: "Settings", zh: "设置" },
  icon: "setup",
  asideIndex: 0,
  isService: false,
  page: Setup,
}
