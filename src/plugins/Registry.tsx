import { createLlamaCppModule } from "../../plugins/llama-cpp/render/Module"
import { createOpenSearchModule } from "./OpenSearch/Module"
import type { TerminalSessions } from "../components/Terminal/Sessions"
import { createFrpcModule, createFrpsModule } from "./Frp/Module"
import { createKafkaModule } from "./Kafka/Module"
import { createNtpModule } from "./NtpServer/Module"
import type { AppModules, ModuleDefinition } from "../core/AppModules"
import type { PluginCatalog } from "../bridge"
import { MemoryPage } from "./AIMemory/render/Index"
import { releaseShortcuts } from "../../plugins/command-shortcuts/render/manager"
import { ShortcutsPage } from "../../plugins/command-shortcuts/render/Index"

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
const services = new Map<string, (modules: AppModules, sessions: TerminalSessions) => ModuleDefinition>([
  ["llama-cpp", () => createLlamaCppModule()],
  ["opensearch", (_, sessions) => createOpenSearchModule(sessions)],
  ["frpc", () => createFrpcModule()],
  ["frps", () => createFrpsModule()],
  ["ntp-server", () => createNtpModule()],
  ["kafka", modules => createKafkaModule(() => { modules.openRelated("java") })],
])

export function beginPluginChange(modules: AppModules, id: string) {
  // Market IDs are data, not authority to evict a built-in module.
  if (!services.has(id) && !adapters.some(adapter => adapter.typeFlag === id)) return
  const owner = modules.get(id)
  if (owner) return modules.beginReplacement(owner)
}

export function registerPlugins(modules: AppModules, report: PluginCatalog, sessions: TerminalSessions) {
  for (const [id, create] of services) {
    const enabled = report.items.some(item => item.id === id && item.module === id &&
      item.executable && item.enabledPreference !== false)
    const owner = modules.get(id)
    if (!enabled && owner) modules.revoke(owner)
    else if (enabled && !owner) modules.register(create(modules, sessions))
  }
  for (const adapter of adapters) {
    const id = adapter.typeFlag
    const active = report.items.some(
      (item) => item.id === id && item.module === id && item.executable && item.enabledPreference !== false,
    )
    const existing = modules.get(id)
    if (!active && existing) modules.revoke(existing)
    else if (active && !existing) modules.register({ ...adapter })
  }
}
