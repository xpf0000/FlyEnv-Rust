// Adapt the original reactiveBind and private IPC boundary to NSH signals.
// No registry-provided script, module name or route is evaluated here.
import { Clipboard, signal } from "nsh"
import { FlyEnv } from "flyenv-native"
import { request } from "../../../bridge"
import { mcpConnection } from "../../../bridge/McpConnection"
import { notify } from "../../../core/Notification"
import { locale } from "../../../lang"
import { MemoryController, type MemoryControllerDeps } from "./controller"
import { MemoryT as T } from "./lang"

export function reactiveBind<T extends object>(instance: T, fields: readonly (keyof T)[]): T {
  for (const key of fields) {
    const slot = signal<T[keyof T]>(instance[key])
    Object.defineProperty(instance, key, {
      enumerable: true,
      configurable: true,
      get: () => slot(),
      set: (value: T[keyof T]) => slot.set(value),
    })
  }
  return instance
}
export function callMemory<T>(method: string, ...args: unknown[]): Promise<T> {
  return request<T>("plugins.memory", { method, args })
}
export async function openPath(path: string) {
  await callMemory("openDirectory", path)
}
const listeners = new Set<string>()
const ipc: MemoryControllerDeps["ipc"] = {
  sendSensitive(command, ...args) {
    const key = crypto.randomUUID()
    listeners.add(key)
    return {
      key,
      then(cb) {
        const task =
          command === "app-fork:ai-memory" && typeof args[0] === "string"
            ? callMemory(args[0], ...args.slice(1))
            : request("plugins.memory", { method: "diagnostics", args: [] })
        void task.then(
          (data) => {
            if (listeners.has(key)) cb(key, { code: 0, data })
          },
          () => {
            if (listeners.has(key)) cb(key, { code: 1 })
          },
        )
      },
    }
  },
  off(key) {
    listeners.delete(key)
  },
}
async function copy(text: string) {
  if ((await Clipboard.writeText(text)) === "failed") throw new Error("clipboard_unavailable")
}
export const MemoryManager = reactiveBind(
  new MemoryController({
    ipc,
    id: () => crypto.randomUUID(),
    readPreferences: () => callMemory("readPreferences"),
    writePreferences: (value) => callMemory<void>("writePreferences", value),
    chooseProject: async () => (await FlyEnv.chooseProjectDirectory()) ?? undefined,
    openPath,
    openTerminal: (path) => callMemory<void>("openTerminal", path),
    copyRules: async () => copy(await callMemory<string>("rules", locale() === "zh-CN")),
    downloadRules: () => FlyEnv.exportMemoryRules(locale() === "zh-CN"),
    copyVerification: () => copy(T("verificationPrompt")),
    readConnection: async () => {
      const [config, status] = await Promise.all([mcpConnection().getConfig(), mcpConnection().status()])
      return {
        running: status.running,
        http: true,
        enabledCount: config.enabledTools.filter((name) =>
          ["search", "get", "store", "update", "forget"].some((method) => name === "flyenv_memory_" + method),
        ).length,
      }
    },
    configure: async (client) => ({ success: await mcpConnection().register(client) }),
    notify: (kind, key) => notify(undefined, T(key), kind === "error"),
  }),
  [
    "relinkedProject",
    "preferredTarget",
    "projectsResult",
    "searchResult",
    "detail",
    "callsResult",
    "recoveryResult",
    "runtimeResult",
    "searchBusy",
    "detailBusy",
    "projectsBusy",
    "mutation",
    "actions",
    "connection",
  ],
)
