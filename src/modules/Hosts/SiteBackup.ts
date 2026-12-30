import { platform, signal } from "nsh"
import { TomcatPanel } from "flyenv-native"
import { BackendError, nativeFailure, type Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { fail, notify } from "../../core/Notification"
import type { LegacySiteActions } from "./LegacySiteImport"
import type { LegacySitesPreview, Operations, SiteList } from "./Wire"
import { siteText } from "./lang"

// A native Windows selection may outlive the visible route. Its preview
// belongs to that visit, while a confirmed registration belongs to Sites.
export function createSiteImport(
  client: ModuleClient<Installation, Operations>,
  current: () => boolean,
  registered: (result: SiteList) => Promise<void>,
) {
  const windows = platform.os === "windows"
  if (!windows && platform.os !== "macos") return
  const initial = signal<LegacySitesPreview | undefined>(undefined)
  const visible = signal(false)
  let visit = 0
  let picking = false
  function close() {
    visible.set(false)
    initial.set(undefined)
  }
  function take(token: string) {
    if (!windows) return true
    if (initial()?.token !== token) return false
    initial.set(undefined)
    return true
  }
  const cancel = (token: string) => client.specific("cancelLegacySites", { token })
  const actions: LegacySiteActions = {
    preview: path => client.specific("previewLegacySites", { path }),
    cancel: async token => take(token) && cancel(token),
    async apply(token) {
      if (!take(token)) throw new BackendError("staleImport", siteText("backupChanged"))
      const page = visit
      const result = await client.specific("applyLegacySites", { token })
      // The Windows privilege choice must be visible above the main page.
      if (windows && page === visit && current()) close()
      await registered(result)
    },
  }
  async function open() {
    if (!current() || picking || visible()) return
    if (!windows) { visible.set(true); return }
    const page = visit
    picking = true
    try {
      const raw = await TomcatPanel.previewWebSites()
      if (!raw) return
      const plan = JSON.parse(raw) as LegacySitesPreview
      if (!current() || page !== visit) {
        await cancel(plan.token)
        return
      }
      initial.set(plan)
      visible.set(true)
    } catch (error) {
      if (!current() || page !== visit) return
      const cause = nativeFailure(error, false)
      if (cause.code === "legacySitesLimit" || cause.code === "legacySites")
        notify(undefined, siteText(cause.code === "legacySites" ? "importFailed" : "importTooLarge"), true)
      else fail(cause)
    } finally { picking = false }
  }
  function leave() {
    if (!windows) return
    visit++
    const token = initial()?.token
    if (token) void actions.cancel(token).catch(() => {})
    close()
  }
  return { actions, visible, initial, close, open, leave }
}
