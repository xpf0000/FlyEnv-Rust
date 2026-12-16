// FlyEnv c39c72d plugins/ntp-server/render/settings.ts
import { signal } from "nsh"
import type { ConfigFile } from "../../../bridge"
import type { ModuleClient } from "../../../bridge/ModuleClient"
import { confirm } from "../../../components/UI"
import { DocumentController, type DocumentProvider } from "../../../core/Module/DocumentController"
import { fail, notify } from "../../../core/Notification"
import { t as common } from "../../../lang"
import { parseConfig, settingsFromConfig, type ConfigSnapshot } from "../config"
import { t } from "./lang"

// The requests have independent lifetimes. Timing out only ends observation.
// Late completions cannot publish an old file or overwrite a newer request.
function observe(request: Promise<ConfigFile>) {
  return new Promise<ConfigFile>((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error(t("requestTimeout"))), 30_000)
    void request.then(resolve, reject).finally(() => clearTimeout(timer))
  })
}

export function createSettings(client: ModuleClient, save: DocumentProvider["save"], current = () => true) {
  let initializing: Promise<string | undefined> | undefined
  let reading: Promise<ConfigSnapshot | undefined> | undefined
  const error = signal("")
  const document = new DocumentController({
    read: () => observe(client.readConfig()),
    save,
    saved: file => { if (current()) notify("saved", file.path) },
    discard: () => confirm(common("reload"), common("discard")),
    fail: cause => {
      if (!current()) return
      if (document.loading()) error.set(cause instanceof Error ? cause.message : String(cause))
      else fail(cause)
    },
  })

  function prepareConfig() {
    if (!current()) return Promise.resolve(undefined)
    if (initializing) return initializing
    if (document.dirty() || document.saving()) return Promise.resolve(document.file()?.path)
    error.set("")
    initializing = document.load()
      .then(() => !current() || error() ? undefined : document.file()?.path)
      .finally(() => { initializing = undefined })
    return initializing
  }

  function load() {
    // Usage reads the saved file without creating it or consuming an editor draft.
    if (!current()) return Promise.resolve(undefined)
    reading ??= observe(client.readConfig("getSettings"))
      .then(file => current() ? { path: file.path, exists: true, settings: settingsFromConfig(parseConfig(file.text)) } : undefined)
      .catch(() => undefined)
      .finally(() => { reading = undefined })
    return reading
  }

  return { document, busy: document.loading, error, prepareConfig, load }
}

export type SettingsController = ReturnType<typeof createSettings>
