import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { Operations } from "./Wire"

export type FileAccess = <T>(operation: () => Promise<T>) => Promise<T>

// Share the version tabs and site drawer's privilege owner. Metadata,
// reveal and native import/export do not inherit the editor's authority.
export function tomcatFiles(client: ModuleClient<Installation, Operations>, access?: FileAccess) {
  const file = <T>(operation: () => Promise<T>) => access ? access(operation) : operation()
  const observe = (kind: string) => client.specific("documentState", { kind })
  return {
    read: (kind?: string) => file(() => client.readConfig(kind)),
    save: (text: string, revision: string) => file(() => client.saveConfig(text, revision)),
    tools: (key: string) => {
      const tools = client.configToolsFor(key)
      return {
        ...tools,
        compareWithImported: true,
        defaultAvailable: async () => (await observe(key)).exists,
        defaults: () => file(tools.defaults),
        // Conf/setup.ts suggests apache-custom.conf for both XML tabs.
        exportFile: (_name: string, text: string) => tools.exportFile("apache.conf", text),
      }
    },
    logState: access ? observe : undefined,
    log: (...args: Parameters<typeof client.readLog>) => file(() => client.readLog(...args)),
    clear: (...args: Parameters<typeof client.clearLog>) => file(() => client.clearLog(...args)),
    reveal: client.revealLog,
  }
}
