import { platform, signal } from "nsh"
import { nginx, watchDownload, type Download, type Version } from "../../bridge"
import { t } from "../../lang/index"
import { fail } from "../../core/Notification"
import { scan } from "../../store"
import { confirm } from "../../components/UI/index"
import type {
  PackageCommand,
  VersionManagerProvider,
} from "../../components/VersionManager/Provider"

const catalog = signal<Version[]>([])
const transfer = signal<Download | null>(null)
const loading = signal(false)
const catalogError = signal("")
let loaded = false
export async function loadCatalog() {
  if (loading()) return
  loading.set(true)
  catalogError.set("")
  try {
    catalog.set(await nginx<Version[]>("catalog"))
    loaded = true
  } catch (err) {
    catalogError.set(err instanceof Error ? err.message : String(err))
  } finally {
    loading.set(false)
  }
}
const active = () => ["downloading", "verifying", "installing"].includes(transfer()?.state ?? "")
export function createVersionProvider(
  onTerminal: (action: PackageCommand) => void,
): VersionManagerProvider {
  const mutating = signal(false)
  const enter = () => {
    if (!loaded) void loadCatalog()
    const stopWatching = watchDownload((next) => {
      const before = transfer()
      transfer.set(next)
      if (next.state === "installed" && before?.state !== "installed") {
        void scan()
        void loadCatalog()
      }
    })
    return stopWatching
  }
  const download = async (v: Version) => {
    if (mutating() || active()) return
    mutating.set(true)
    try {
      transfer.set(await nginx<Download>("download", { version: v.version }))
    } catch (err) {
      fail(err)
    } finally {
      mutating.set(false)
    }
  }
  const remove = async (v: Version) => {
    if (mutating() || !(await confirm(t("uninstall"), t("confirmRemove", { version: v.version }))))
      return
    mutating.set(true)
    try {
      await nginx("uninstall", { version: v.version, confirmed: true })
      await Promise.all([scan(), loadCatalog()])
    } catch (err) {
      fail(err)
    } finally {
      mutating.set(false)
    }
  }
  const brew = async (action: "install" | "uninstall" | "version") => {
    if (
      action === "version" ||
      (await confirm("Homebrew", t("confirmBrew", { command: "brew " + action + " nginx" })))
    )
      onTerminal(action)
  }
  return {
    homepage: { label: "nginx.org", url: "https://nginx.org/en/download.html" },
    static: {
      catalog,
      transfer,
      loading,
      busy: mutating,
      active,
      error: catalogError,
      enter,
      refresh: loadCatalog,
      download,
      uninstall: remove,
      cancel: async () => {
        try {
          transfer.set(await nginx<Download>("cancel"))
        } catch (err) {
          fail(err)
        }
      },
    },
    brew:
      platform.os === "windows"
        ? undefined
        : {
            formula: "nginx",
            run: (action) => {
              if (action === "shell") onTerminal(action)
              else void brew(action)
            },
          },
  }
}
