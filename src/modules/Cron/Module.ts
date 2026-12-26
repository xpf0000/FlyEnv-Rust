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
interface SiteTarget { id:string; name:string; root:string }
type CronDefinition = ModuleDefinition & {
  openSite(site: SiteTarget, items: SiteTarget[], navigate: () => boolean): void
}

// Only an exact, positive, safe decimal ID is a legacy numeric scope.
// Leading zeroes and the full registration IDs are significant.
function hostId(id: string): number | string {
  const n = Number(id)
  return Number.isSafeInteger(n) && n > 0 && String(n) === id ? n : id
}

export function createCronModule(
  client: CronClient = new ModuleClient<Installation, Operations>("cron"),
  licensed = hasActiveLicense,
): CronDefinition {
  const snapshot = signal<Snapshot | undefined>(undefined)
  const sites = signal<SiteTarget[]>([])
  const filter = signal("all")
  const scope = () => filter() === "all" ? undefined : filter() === "global" ? 0 : hostId(filter().slice(5))
  const selected = () => sites().find(site => "site:" + site.id === filter())
  const receive = (value: Snapshot) => {
    if (!active) return
    const only = scope()
    // Mutations return all jobs for the legacy Cron page. Retain the route
    // scope after save, removal and schedule changes.
    snapshot.set(only === undefined ? value : {...value, jobs:value.jobs.filter(job => (job.hostId ?? 0) === only)})
  }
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
    const only = scope()
    receive(await client.specific("jobs", only === undefined ? {} : {hostId:only}))
  }
  const load = () => task(refresh)
  const model = {
    snapshot, busy, error, draft, history, load, systemTasks, filter,
    filters: () => sites().length ? [
      {value:"all",title:cronText("allTasks")}, {value:"global",title:cronText("global")},
      ...sites().map(site => ({value:"site:"+site.id, title:site.name})),
    ] : [],
    changeFilter(value:string) {
      if (busy() || draft() || value === filter()) return
      if (value !== "all" && value !== "global" && !sites().some(site => "site:"+site.id === value)) return
      snapshot.set(undefined)
      filter.set(value)
      void load()
    },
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
      const owner = job ? sites().find(site => hostId(site.id) === job.hostId) : selected()
      draft.set({ original: job, revision, dirty: false, value: job ? {...job.draft, workDir:job.draft.workDir || owner?.root} : {
        workDir: owner?.root,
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
          id: editing.original?.id, hostId: editing.original ? editing.original.hostId ?? undefined : scope(),
          revision: editing.revision, draft: editing.value, applySystem,
        })
        if (active) { receive(result); draft.set(null) }
      })
    },
    toggle: (job: Job, revision: string) => task(async () => {
      const result = await client.specific("saveJob", {
        id:job.id, hostId:job.hostId ?? undefined, revision, applySystem:true,
        draft:{...job.draft, enabled:!job.draft.enabled},
      })
      receive(result)
    }),
    remove: (target: Removal) => task(async () => {
      const result = await client.specific("removeJob", target)
      receive(result)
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
    openSite(site, items, navigate) {
      if (busy() || draft()) {
        fail(cronText("finishEdit"))
        return
      }
      if (!items.some(entry => entry.id === site.id) || !site.id || site.id === "0") {
        fail(cronText("invalidSite"))
        return
      }
      if (!navigate()) return
      sites.set(items.map(({id, name, root}) => ({id,name,root})))
      filter.set("site:"+site.id)
      history.set(null)
      snapshot.set(undefined)
      void load()
    },
    initialize: () => snapshot() ? Promise.resolve(true) : load(),
    page: () => Page({ model }),
    dirty: () => draft()?.dirty ?? false,
    inUse: busy,
    dispose: () => { active = false },
  }
}
