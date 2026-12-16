import type { AppModules, ModuleDefinition } from "../core/AppModules"
import type { PluginCatalog } from "../bridge"
import { MemoryPage } from "./AIMemory/render/Index"
import { releaseShortcuts } from "./CommandShortcuts/render/manager"
import { ShortcutsPage } from "./CommandShortcuts/render/Index"

// The host verifies the installed manifest, origin and worker on disk. Never
// resolve a JS entry point or dispatch a module name supplied by a catalog.
const adapters: ModuleDefinition[] = [
  {
    typeFlag: "ai-memory",
    moduleType: "ai",
    label: { en: "AI Memory", zh: "AI 记忆" },
    icon: "ai-memory",
    asideIcon: { size: 22, contain: true, originalColors: true },
    asideIndex: 6,
    isService: false,
    isTray: false,
    platforms: ["macOS"],
    page: () => <MemoryPage />,
  },
  {
    typeFlag: "command-shortcuts",
    dispose: releaseShortcuts,
    moduleType: "console",
    label: { en: "Command Shortcuts", zh: "快捷命令" },
    icon: "terminal",
    asideIcon: { size: 18, contain: true },
    asideIndex: 5,
    isService: false,
    isTray: false,
    platforms: ["macOS"],
    page: () => <ShortcutsPage />,
  },
]
export function registerPlugins(modules: AppModules, report: PluginCatalog) {
  for (const adapter of adapters) {
    const id = adapter.typeFlag
    const active = report.items.some(
      (item) => item.id === id && item.module === id && item.executable && item.enabledPreference !== false,
    )
    if (!active) modules.remove(id)
    else if (!modules.get(id)) modules.register(adapter)
  }
}
