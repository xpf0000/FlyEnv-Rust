import { signal } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { ModuleDefinition } from "../../core/AppModules"
import { hasActiveLicense } from "../../store/License"
import { fail } from "../../core/Notification"
import { Page } from "./Page"
import { cronText } from "./lang"
import type { Draft, Job, Operations, Record as JobRun, Removal, Snapshot, SystemTasks, Target } from "./Wire"

type CronClient = Pick<ModuleClient<Installation, Operations>, "specific">
export function createCronModule(
  client: CronClient = new ModuleClient<Installation, Operations>("cron"),
  licensed = hasActiveLicense,
): ModuleDefinition {
  const snapshot = signal<Snapshot | undefined>(undefined)
  const systemTasks = signal<SystemTasks | null>(null)
  const busy = signal(false)
  const error = signal("")
  const draft = signal<{ value: Draft; original?: Job; revision: string; dirty: boolean } | null>(null)
  const history = signal<{ name: string; records: JobRun[] } | null>(null)
  let active = true
  const task = async (work: () => Promise<void>) => {
    if (!active || busy()) return false
    busy.set(true)
    error.set("")
    try {
      await work()
      return active
    } catch (cause) {
      if (active) {
        error.set(cause instanceof Error ? cause.message : String(cause))
        fail(cause)
      }
      return false
    } finally {
      if (active) busy.set(false)
    }
  }
  const refresh = async () => {
    const value = await client.specific("jobs", {})
    if (active) snapshot.set(value)
  }
  const load = () => task(refresh)
  const model = {
    snapshot, busy, error, draft, history, load, systemTasks,
    loadSystem: () => task(async () => {
      systemTasks.set(null)
      const result = await client.specific("systemTasks", {})
      if (active) systemTasks.set(result)
    }),
    async open(job?: Job) {
      const revision = snapshot()?.revision
      if (!revision || busy()) return
      if (!job && snapshot()?.jobs.length) {
        let allowed = false
        if (!await task(async () => { allowed = await licensed() })) return
        if (!allowed) {
          error.set(cronText("licenseRequired"))
          return
        }
      }
      error.set("")
      draft.set({ original: job, revision, dirty: false, value: job?.draft ?? {
        name: "", command: "", schedule: "*/15 * * * *", enabled: false,
      } })
    },
    update(patch: Partial<Draft>) {
      const editing = draft()
      if (editing && !busy()) draft.set({ ...editing, value: { ...editing.value, ...patch }, dirty: true })
    },
    async save(applySystem?: boolean) {
      const editing = draft()
      if (!editing) return false
      return task(async () => {
        const result = await client.specific("saveJob", {
          id: editing.original?.id, hostId: editing.original?.hostId ?? undefined,
          revision: editing.revision, draft: editing.value, applySystem,
        })
        if (active) { snapshot.set(result); draft.set(null) }
      })
    },
    toggle: (job: Job, revision: string) => task(async () => {
      const result = await client.specific("saveJob", {
        id:job.id, hostId:job.hostId ?? undefined, revision, applySystem:true,
        draft:{...job.draft, enabled:!job.draft.enabled},
      })
      if (active) snapshot.set(result)
    }),
    remove: (target: Removal) => task(async () => {
      const result = await client.specific("removeJob", target)
      if (active) snapshot.set(result)
    }),
    run: (target: Target, name: string) => task(async () => {
      const result = await client.specific("runJob", target)
      if (!active) return
      history.set({ name, records: [result] })
      await refresh()
    }),
    openHistory: (job: Job) => task(async () => {
      const records = await client.specific("history", { id: job.id })
      if (active) history.set({ name: job.draft.name, records: records.slice().reverse() })
    }),
  }
  return {
    typeFlag: "cron", moduleType: "other", label: { en: "Cron Jobs", zh: "定时任务" },
    icon: "time", asideIndex: 1, isService: false, isTray: false,
    platforms: ["macOS", "Windows", "Linux"], capabilities: [],
    initialize: () => snapshot() ? Promise.resolve(true) : load(),
    page: () => Page({ model }),
    dirty: () => draft()?.dirty ?? false,
    inUse: busy,
    dispose: () => { active = false },
  }
}
