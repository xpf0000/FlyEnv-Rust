import { signal } from "nsh"
import type { ConnectClient } from "./connect-controller"

// Persist the user's choice across page round trips. Reads never assign this value.
const selection = signal<ConnectClient>("codex")
export function memoryConnectionClient() {
  return {
    get value() { return selection() },
    set value(client: ConnectClient) { selection.set(client) }
  }
}
