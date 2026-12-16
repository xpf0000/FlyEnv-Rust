import type { AppModules } from "../core/AppModules"
import type { PluginCatalog } from "../bridge"
import { MemoryPage } from "./AIMemory/render/Index"

// The host verifies the installed manifest, origin and worker on disk. Never
// resolve a JS entry point or dispatch a module name supplied by a catalog.
export function registerPlugins(modules: AppModules, report: PluginCatalog) {
  const id = "ai-memory"
  const active = report.items.some(
    (item) => item.id === id && item.module === id && item.executable && item.enabledPreference !== false,
  )
  if (!active) {
    modules.remove(id)
  } else if (!modules.get(id)) {
    modules.register({
      typeFlag: id,
      moduleType: "ai",
      label: { en: "AI Memory", zh: "AI 记忆" },
      icon: id,
      asideIcon: { size: 22, contain: true, originalColors: true },
      asideIndex: 6,
      isService: false,
      isTray: false,
      platforms: ["macOS"],
      page: () => <MemoryPage />,
    })
  }
}
