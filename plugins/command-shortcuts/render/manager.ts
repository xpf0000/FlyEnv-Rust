import { request, BackendError } from "./host"
import { notify } from "../../../src/core/Notification"
import { reactiveBind } from "../../../src/plugins/reactiveBind"
import { CommandShortcutsController } from "./controller"
import { ShortcutsT } from "./lang"
import { openDirectoryPath } from "./path"

async function send<T>(method: string, input: unknown, fallback: string): Promise<T> {
  try {
    return await request<T>("plugins.shortcuts", { method, input })
  } catch (error) {
    if (
      error instanceof BackendError &&
      ["invalidCatalog", "invalidCommand", "invalidDirectory", "launchUnknown"].includes(error.code)
    )
      throw new Error(error.code)
    throw new Error(fallback)
  }
}

// Time out the observer only. A late system handoff must never be replayed.
function handoff(method: string, input: unknown, failure: string, timeout = failure) {
  return new Promise<unknown>((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(timeout)), 60_000)
    void send<unknown>(method, input, failure)
      .then((value) => {
        if (value === true || (method === "openPath" && typeof value === "string")) resolve(value)
        else reject(new Error(failure))
      }, reject)
      .finally(() => clearTimeout(timer))
  })
}

import { signal } from "nsh"

export const dialogError = signal("")
let activeForm = false
export function enterForm() {
  activeForm = true
  dialogError.set("")
  return () => {
    activeForm = false
    dialogError.set("")
  }
}

function createManager() {
  const epoch = installation
  return reactiveBind(
    new CommandShortcutsController({
      read: () => send("read", null, "loadFailed"),
      write: (value) => send<void>("write", value, "saveFailed"),
      id: () => crypto.randomUUID(),
      openPath: (path) =>
        openDirectoryPath(
          path,
          (dir) => handoff("validateDirectory", { path: dir }, "pathOpenFailed"),
          (dir) =>
            epoch === installation
              ? handoff("openPath", { path: dir }, "pathOpenFailed")
              : Promise.reject(new Error("pathOpenFailed")),
        ),
      launch: async (input) => {
        await handoff("openTerminal", input, "launchFailed", "launchUnknown")
      },
      notify: (type, message) => {
        if (epoch !== installation) return
        if (activeForm && type === "error") dialogError.set(ShortcutsT(message))
        else notify(undefined, ShortcutsT(message), type === "error")
      },
    }),
    ["folders", "initialized", "loading", "saving", "loadError", "operations", "pathOperations"],
  )
}
let installation = 0
export let CommandShortcutsManager = createManager()
export function releaseShortcuts() {
  installation++
  CommandShortcutsManager = createManager()
}
