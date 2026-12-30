import { signal } from "nsh"
import { t } from "../lang/index"

export interface Notice {
  key?: string
  detail?: string
  params?: Record<string, string | number>
  time: string
  bad: boolean
  pending?: boolean
  warning?: boolean
  plain?: boolean
  onEscape?: () => void
}
export const notices = signal<Notice[]>([])
export const notice = signal<Notice | null>(null)
let timeout: ReturnType<typeof setTimeout> | undefined
export function recordNotice(key?: string, detail?: string, bad = false, params?: Notice["params"]) {
  const event = { key, detail, params, bad, time: new Date().toLocaleTimeString() }
  notices.update((items) => [event, ...items].slice(0, 60))
  return event
}
export function notify(key?: string, detail?: string, bad = false, params?: Notice["params"], onEscape?: () => void) {
  const event = recordNotice(key, detail, bad, params)
  // Only the live overlay may forward Escape. History must not retain an
  // editor callback after the message or the page has been closed.
  notice.set(onEscape ? { ...event, onEscape } : event)
  clearTimeout(timeout)
  timeout = setTimeout(() => notice.set(null), bad ? 12000 : 4000)
}
// Long operations dismiss only their own notice, even if another action has replaced it.
export function pendingNotice(key: string): () => void {
  const event: Notice = { key, pending: true, time: new Date().toLocaleTimeString(), bad: false }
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
export const windowMessages = signal<ReturnType<typeof createMessage>[]>([])
function createMessage(event: Notice) {
  let timer: ReturnType<typeof setTimeout> | undefined
  const pause = () => clearTimeout(timer)
  const dismiss = () => {
    pause()
    windowMessages.update(items => items.filter(item => item.event !== event))
  }
  const resume = () => {
    pause()
    if (!event.pending) timer = setTimeout(dismiss, 3000)
  }
  return { event, pause, resume, dismiss }
}

function showMessage(event: Notice) {
  notices.update(items => [event, ...items].slice(0, 60))
  const item = createMessage(event)
  windowMessages.update(items => [...items, item])
  item.resume()
  return item.dismiss
}

// ElMessage without showClose. Other notices retain their existing lifetime.
export function briefMessage(key: string, bad = false) {
  return showMessage({ key, bad, plain: true, time: new Date().toLocaleTimeString() })
}

export function messageSuccess(key: string) {
  return showMessage({ key, bad: false, time: new Date().toLocaleTimeString() })
}

export function messagePending(key: string) {
  return showMessage({ key, bad: false, pending: true, time: new Date().toLocaleTimeString() })
}

// A closing window may reject a notification. A completed installation or
// file write still owns its result, including any remaining read-back.
export function showHelperNotice<T>(show: () => T): T | undefined {
  try { return show() } catch { return undefined }
}

// Element.ts formats these endpoints only for the displayed warning, error
// or installation diagnostic. Keep the original failure and code untouched.
export function formatHelperConnectionError(text: string): string {
  return text.replace(
    /(?:(?:AppHelper)?Error:\s*)*connect\s+(?:ENOENT|ECONNREFUSED)\s+(?:\\\\\.\\pipe\\FlyEnv\.Helper\.[a-f0-9]{32}|\/run\/flyenv-helper\/helper\.sock|\/private\/var\/run\/flyenv-helper\/helper\.sock)(?=$|[\s'"),;])/giu,
    () => t("helper.needInstallHelper"),
  )
}

export function messageError(error: unknown, key = "operationFailed") {
  const detail = error instanceof Error ? error.message : String(error)
  showMessage({ key, detail: formatHelperConnectionError(detail), bad: true, time: new Date().toLocaleTimeString() })
}

export function messageWarning(key: string, detail: string) {
  showMessage({ key, detail: formatHelperConnectionError(detail), warning: true, bad: false, time: new Date().toLocaleTimeString() })
}
