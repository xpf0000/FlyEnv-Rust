import { request } from "../../bridge"
import { t } from "../../lang/index"

export interface TerminalSize {
  cols: number
  rows: number
}
export interface TerminalOpen extends TerminalSize {
  resumeOnly: boolean
}
export interface TerminalOpened {
  id: number
  pid: number
  resumed: boolean
}
export interface TerminalBatch {
  data: string
  next: number
  truncated: boolean
  more: boolean
  finished: boolean
  error: string | null
  code: number | null
  signal: string | null
}
export interface TerminalChannel {
  read(id: number, after: number): Promise<TerminalBatch>
  write(id: number, data: string): Promise<unknown>
  resize(id: number, size: TerminalSize): Promise<unknown>
  close(id: number): Promise<TerminalBatch>
}
export interface TerminalRequest {
  key: string
  title: () => string
  open: (options: TerminalOpen) => Promise<TerminalOpened>
  channel: TerminalChannel
  observeWhileHidden?: boolean
  onExit?: (code: number) => void
}
export const nativeTerminalChannel: TerminalChannel = {
  read: (id, after) => request<TerminalBatch>("terminal.read", { id, after }),
  write: (id, data) => request("terminal.write", { id, data }),
  resize: (id, size) => request("terminal.resize", { id, ...size }),
  close: (id) => request<TerminalBatch>("terminal.close", { id }),
}
interface ShellOptions {
  module?: string
  cwd?: string
  env?: Record<string, string>
  onExit?: (code: number) => void
}
export function shellTerminal(key = "flyenv-shell", options: ShellOptions = {}): TerminalRequest {
  return {
    key,
    title: () => t("terminal"),
    open: (size) =>
      request<TerminalOpened>("terminal.open", {
        action: "shell",
        module: options.module,
        key,
        ...size,
        cwd: options.cwd,
        env: options.env,
      }),
    channel: nativeTerminalChannel,
    onExit: options.onExit,
  }
}
