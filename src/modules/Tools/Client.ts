import { Clipboard, effect } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { fail, notify } from "../../core/Notification"
import type { Operations } from "./Wire"

export type ToolClient = ModuleClient<Installation, Operations>

export function queryTool<T>(read: () => () => Promise<T>, receive: (value: T | undefined, problem: unknown) => void) {
  effect(() => {
    const request = read()
    let current = true
    const timer = setTimeout(() => {
      void request().then(value => { if (current) receive(value, undefined) },
        error => { if (current) receive(undefined, error) })
    }, 100)
    return () => { current = false; clearTimeout(timer) }
  })
}

export function copyValue(text: string, successKey = "copied") {
  void Clipboard.writeText(text).then(result => {
    notify(result === "failed" ? "clipboardError" : successKey, undefined, result === "failed")
  }, fail)
}
