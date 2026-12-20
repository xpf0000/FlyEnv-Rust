import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { locale } from "../../lang"
import type { Operations } from "./Wire"

const client = new ModuleClient<Installation, Operations>("tools")
type Form = { key: string[]; dir: string; name: string }

export function captureRequest(action: "read" | "load" | "save" | "capture" | "hide" | "choose" | "record" | "stop", form?: Form) {
  return client.specific("capturer", {
    action, key: form?.key ?? [], dir: form?.dir ?? "", name: form?.name ?? "", chinese: locale() === "zh-CN",
  })
}

export async function chooseCaptureDirectory() {
  return (await captureRequest("choose")).dir
}

let pending = Promise.resolve<string[]>([])
export async function recordShortcut(enabled: boolean) {
  const send = async () => (await captureRequest(enabled ? "record" : "stop")).key
  pending = pending.then(send, send)
  const result = await pending
  if (enabled) await new Promise<void>(resolve => setTimeout(resolve, 60))
  return result
}
