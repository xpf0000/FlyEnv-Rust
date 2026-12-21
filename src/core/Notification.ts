import { signal } from "nsh"
import { t } from "../lang/index"

export interface Notice {
  key?: string
  detail?: string
  params?: Record<string, string | number>
  time: string
  bad: boolean
}
export const notices = signal<Notice[]>([])
export const notice = signal<Notice | null>(null)
let timeout: ReturnType<typeof setTimeout> | undefined
export function notify(key?: string, detail?: string, bad = false, params?: Notice["params"]) {
  const event = { key, detail, params, bad, time: new Date().toLocaleTimeString() }
  notices.update((items) => [event, ...items].slice(0, 60))
  notice.set(event)
  clearTimeout(timeout)
  timeout = setTimeout(() => notice.set(null), bad ? 12000 : 4000)
}
// Long operations dismiss only their own notice, even if another action has replaced it.
export function pendingNotice(key: string): () => void {
  const event: Notice = { key, time: new Date().toLocaleTimeString(), bad: false }
  clearTimeout(timeout)
  notices.update(items => [event, ...items].slice(0, 60))
  notice.set(event)
  return () => { if (notice() === event) notice.set(null) }
}

export function message(e: Notice): string {
  return [e.key ? t(e.key, e.params) : "", e.detail].filter(Boolean).join(" · ")
}

export function fail(error: unknown, key = "operationFailed") {
  notify(key, error instanceof Error ? error.message : String(error), true)
}

// Window-level messages are independent of the current page and of pendingNotice.
export const errorMessages = signal<ReturnType<typeof createErrorMessage>[]>([])
function createErrorMessage(event: Notice) {
  let timer: ReturnType<typeof setTimeout> | undefined
  const pause = () => clearTimeout(timer)
  const dismiss = () => {
    pause()
    errorMessages.update(items => items.filter(item => item.event !== event))
  }
  const resume = () => {
    pause()
    timer = setTimeout(dismiss, 3000)
  }
  return { event, pause, resume, dismiss }
}

export function messageError(error: unknown, key = "operationFailed") {
  const event = { key, detail: error instanceof Error ? error.message : String(error),
    bad: true, time: new Date().toLocaleTimeString() }
  notices.update(items => [event, ...items].slice(0, 60))
  const item = createErrorMessage(event)
  errorMessages.update(items => [...items, item])
  item.resume()
}
