import claude from "../../../../../assets/icons/claude_code.svg"
import codex from "../../../../../assets/icons/codex.svg"
import anti from "../../../../../assets/icons/antigravity.svg"
import github from "../../../../../assets/icons/github.svg"
import open from "../../../../../assets/icons/opencode.svg"
import kimi from "../../../../../assets/icons/kimi.svg"
import generic from "./Generic.svg"
import { MemoryConnectManager as connect } from "./connect-manager"
import { memoryConnectionClient } from "./navigation"
import type { ConnectClient } from "./connect-controller"

export const clients: { id: ConnectClient; name: string; logo: typeof claude }[] = [
  { id: "claudeCode", name: "Claude Code", logo: claude },
  { id: "antigravity", name: "Antigravity CLI", logo: anti },
  { id: "codex", name: "Codex", logo: codex },
  { id: "copilotCli", name: "GitHub Copilot CLI", logo: github },
  { id: "openCode", name: "OpenCode", logo: open },
  { id: "kimi", name: "Kimi", logo: kimi },
  { id: "generic", name: "", logo: generic }
]
export const client = memoryConnectionClient()
export const current = () => clients.find(c => c.id === client.value)!
export const operation = () => connect.operations[client.value]
export const complete = () => client.value !== "generic" && operation()?.status === "complete"
export const small = "text-xs leading-[19.2px] "
export const body = "text-sm leading-[22.4px] "
export const pathStyle = "mt-2 text-xs leading-[20.4px] font-mono text-memory-muted select-text"
