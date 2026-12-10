import { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import { nativeTerminalChannel, type TerminalRequest } from "../../components/Terminal/Provider"
import type { Operations, PackageEntry, ProjectScriptManager } from "./Wire"

const node = new ModuleClient<Installation, Operations>("node")

export function scriptTerminal(
  id: string, path: string, script: PackageEntry, manager: ProjectScriptManager,
): TerminalRequest {
  return {
    namespace: "node",
    key: JSON.stringify([id, manager, script.name]),
    title: () => path + " · " + manager + " run " + script.name,
    channel: nativeTerminalChannel,
    observeWhileHidden: true,
    open: size => node.specific("runScript", {
      id, manager, script: script.name, expected: script.value, ...size,
    }),
  }
}
