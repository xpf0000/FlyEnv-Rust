import { signal } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { fail, messageError } from "../../core/Notification"
import { lazyModule } from "../../core/Module/LazyService"
import { Index } from "./Index"
import type { LinkTarget, Operations, ServedDirectory } from "./Wire"

export interface HttpServeNative {
  choose(): Promise<boolean>
  watch(listener: (snapshot: string) => void): () => void
  openDirectory(path: string): Promise<void>
  saveQr(target: LinkTarget): Promise<void>
}

export function createHttpServeModule(native: HttpServeNative) {
  return lazyModule({
    typeFlag: "httpserver", moduleType: "webServer", label: { en: "Http Serve", zh: "Http Serve" },
    icon: "http", asideIcon: { size: 19 }, asideIndex: 16,
    isService: false, isTray: false, capabilities: [], platforms: ["macOS"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("httpserver")
    const rows = signal<ServedDirectory[] | undefined>(undefined)
    const reading = signal(false)
    const choosing = signal(false)
    const working = signal<ReadonlySet<string>>(new Set())
    let readGeneration = 0

    const load = async () => {
      if (!current()) return false
      const generation = ++readGeneration
      reading.set(true)
      try {
        const result = await client.specific("list", {})
        if (!current() || generation !== readGeneration) return false
        rows.set(result)
        return true
      } catch (error) {
        if (current() && generation === readGeneration) fail(error)
        return false
      } finally {
        if (current() && generation === readGeneration) reading.set(false)
      }
    }

    // Another directory may complete at the same time. Read a fresh snapshot
    // after settlement so an older operation reply cannot replace newer rows.
    const update = async (work: () => Promise<unknown>) => {
      try {
        if (await work() === false) return
      } catch (error) {
        if (current()) fail(error)
      }
      await load()
    }
    // A drop can finish while the page is unmounted. Use observer changes to
    // request a fresh read through the same generation as button actions.
    const watch = () => native.watch(() => { void load() })
    const change = async (path: string, operation: "start" | "stop" | "remove") => {
      if (!current() || working().has(path)) return
      working.set(new Set(working()).add(path))
      try {
        await update(() => client.specific(operation, { path }))
      } finally {
        if (current()) working.set(new Set([...working()].filter(item => item !== path)))
      }
    }
    const choose = async () => {
      if (!current() || choosing()) return
      choosing.set(true)
      try {
        await update(native.choose)
      } finally {
        if (current()) choosing.set(false)
      }
    }
    const dropped = (error?: string | null) => {
      if (!current()) return
      if (error) fail(error)
      void load()
    }
    return {
      initialize: load,
      page: () => <Index rows={rows()} loading={reading()} choosing={choosing()}
        choose={() => void choose()} retry={() => void load()} watch={watch}
        dropped={dropped} working={working()}
        start={path => void change(path, "start")} stop={path => void change(path, "stop")}
        remove={path => void change(path, "remove")}
        openDirectory={path => void native.openDirectory(path).catch(fail)}
        loadQr={target => client.specific("qr", target)}
        saveQr={async target => {
          try {
            // Prepare before showing the panel. Native save rechecks ownership after selection.
            await client.specific("qr", { ...target, export: true })
            await native.saveQr(target)
          } catch (error) {
            if (current()) messageError(error)
          }
        }} />,
    }
  })
}
