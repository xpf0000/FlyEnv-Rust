import { FlyEnv } from "flyenv-native"
import { signal, type JSX } from "nsh"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { fail } from "../../core/Notification"
import { ComposeBuilder } from "./Builder/Index"
import type { BuilderApi } from "./Builder/Model"
import { ComposePanel, type ComposeModel } from "./Compose"
import { editor } from "./Editor"
import { ContainerPanel, ImagePanel, type ResourceModel } from "./Resources/Index"
import { sessions, withOverwrite } from "./Sessions"
import type { Inventory, Library, Machine, Operations } from "./Wire"

type Status = { running: boolean; error: string }
const message = (e: unknown) => e instanceof Error ? e.message : String(e)
const choose: ResourceModel["choose"] = (kind, suggested) => {
  if (kind === "directory") return FlyEnv.chooseConfigDirectory("")
  if (kind === "load") return FlyEnv.chooseConfigPath("")
  return FlyEnv.chooseSavePath(suggested ?? "docker-compose.yml")
}

export function createPanels(client: ModuleClient<Installation, Operations>, current: () => boolean,
  active: () => Machine | undefined, update: (row: Machine) => void, showImages: (name: string) => void) {
  const tags = signal<Record<string, string[]>>({})
  const zone = signal("UTC")
  const installed = signal(false)
  const library = signal<Library>({ projects: [], mirrors: [] })
  const building = signal(false)
  const files = editor(client)
  const preview = (json: string) => client.specific("preview", { json })
  const mirrors = () => library().mirrors
  const machines = new Map<string, ReturnType<typeof create>>()
  let checking: Promise<boolean> | undefined
  function check() {
    return checking ??= client.specific("hasCompose", {}).then(ok => {
      installed.set(ok)
      return ok
    }).finally(() => { checking = undefined })
  }
  let initial: Promise<void> | undefined
  function initialize() {
    initial = client.specific("projects", {}).then(lib => library.set(lib)).catch(fail)
    void check().catch(fail)
    void client.specific("catalog", {}).then(data => {
      zone.set(data.zone)
      tags.set(JSON.parse(data.json))
    }).catch(() => { /* Tags are optional. Manual image names remain available offline. */ })
  }
  const tasks = sessions(client, current, (name, action, scope, success) => {
    if (action === "installCompose") void check().catch(fail)
    const entry = machines.get(name)
    if (!entry || entry.resources.identity() !== scope) return
    if (action === "commit" && success) showImages(name)
    void entry.load(true).then(() => entry.status()).catch(fail)
  })
  let instance = 0
  function create(m: Machine) {
    const epoch = ++instance
    const name = m.name
    const live = () => current() && machines.get(name) === state
    const data = signal<Inventory | undefined>(undefined)
    const loading = signal(false)
    const querying = signal(false)
    const working = signal<string[]>([])
    const errors = signal(new Map<string, string>())
    const statuses = signal(new Map<string, Status>())
    const selection = (id: string) => ({ name, connection: data()?.connection ?? { name: "", uri: "" }, id })
    const identity = () => JSON.stringify([epoch, selection(""), data()?.machine.socket])
    const pending = () => tasks.pending(identity())
    let request: Promise<void> | undefined
    let generation = 0
    let query = 0
    function load(force: boolean, panel = "All"): Promise<void> {
      if (!force && request) return request
      if (!force && data()) return Promise.resolve()
      if (!data() || request) panel = "All"
      const token = ++generation
      loading.set(true)
      return request = client.specific("inventory", { name, panel }).then(result => {
        if (!live() || token !== generation) return
        const previous = data()
        if (panel !== "All" && previous && (previous.connection.uri !== result.connection.uri || previous.connection.name !== result.connection.name)) {
          void load(true)
          return
        }
        if (previous && previous.connection.uri === result.connection.uri && previous.connection.name === result.connection.name) {
          if (panel === "Container" || result.imageError) result.images = previous.images
          if (panel === "Image" || result.containerError) result.containers = previous.containers
        }
        if (panel !== "Image" && !result.containerError) {
          errors.update(previous => {
            const next = new Map(previous)
            for (const row of result.containers) next.delete(row.id)
            return next
          })
        }
        data.set(result)
        update({ ...result.machine, isDefault: m.isDefault })
        if (result.imageError || result.containerError) fail(new Error([result.imageError, result.containerError].filter(Boolean).join("\n")))
      }).catch(error => {
        if (live() && token === generation) fail(error)
      }).finally(() => {
        if (token === generation) { request = undefined; loading.set(false) }
      })
    }
    async function status() {
      const token = ++query
      querying.set(true)
      try {
        await Promise.all([initial, request])
        if (!live() || query !== token || !data() || !await check()) return
        const before = identity()
        const results = await Promise.all(library().projects.map(async row => {
          const selectionForRow = selection(row.id)
          try {
            const running = await client.specific("compose", { selection: selectionForRow, action: "ps" })
            return [row.id, { running, error: "" }] as const
          } catch (error) {
            return [row.id, { running: false, error: message(error) }] as const
          }
        }))
        if (live() && query === token && before === identity()) {
          statuses.set(new Map<string, Status>(results))
          errors.update(previous => {
            const next = new Map(previous)
            for (const [id, value] of results) if (!value.error) next.delete(id)
            return next
          })
        }
      } finally { if (token === query) querying.set(false) }
    }
    async function run(id: string, action: () => Promise<void>) {
      if (working().includes(id) || !live()) return
      working.update(ids => [...ids, id])
      try {
        await action()
        errors.update(old => { const next = new Map(old); next.delete(id); return next })
      } catch (error) {
        errors.update(old => new Map(old).set(id, message(error)))
        throw error
      } finally { working.update(ids => ids.filter(value => value !== id)) }
    }
    const resources: ResourceModel = {
      machine: () => data()?.machine ?? m, images: () => data()?.images ?? [], containers: () => data()?.containers ?? [],
      tags, mirrors, identity, pending, choose, preview, reopen: tasks.reopen,
      busy: id => working().includes(id) || pending().some(job => job.resource === id && !["logs", "exec"].includes(job.action)),
      statusError: id => errors().get(id),
      info: id => client.specific("containerInfo", selection(id)),
      action: (action, id) => run(id, async () => {
        await client.specific("resourceAction", { selection: selection(id), action, confirmed: action.startsWith("remove") })
        await load(true)
      }),
      task: async (action, id, value) => { if (live()) tasks.start(identity(), selection(id), action, value) },
      create: async (dir, json) => {
        if (!live()) return false
        return new Promise<boolean>(resolve => tasks.start(identity(), selection(""), "create", dir, json, resolve))
      },
    }
    const compose: ComposeModel = {
      installed, projects: () => library().projects,
      running: id => !!statuses().get(id)?.running,
      error: id => errors().get(id) || statuses().get(id)?.error || "",
      busy: id => working().includes(id) || pending().some(job => job.resource === id && ["installCompose","upTerminal","downTerminal"].includes(job.action)),
      refresh: () => void status().catch(fail),
      choose: () => choose("load"), edit: files.edit, build: () => building.set(true),
      save: async project => {
        if (!live()) return false
        const previous = library().projects.find(p => p.id === project.id) ?? project
        try {
          library.set(await client.specific("saveProject", { project, previous, selection: selection(project.id), confirmed: false }))
          return true
        } finally {
          if (project.id) void load(true)
          compose.refresh()
        }
      },
      remove: project => run(project.id, async () => {
        library.set(await client.specific("removeProject", { project, previous: project, selection: selection(project.id), confirmed: true }))
        compose.refresh()
      }),
      action: async (id, action) => {
        if (action !== "up" && action !== "down") return tasks.start(identity(), selection(id), action)
        await run(id, async () => {
          await client.specific("compose", { action, selection: selection(id) })
          await load(true)
          await status()
        })
      },
    }
    const state = { load, status, resources, compose, loading, querying, working }
    return state
  }
  function get(m: Machine) {
    let state = machines.get(m.name)
    if (!state) { state = create(m); machines.set(m.name, state) }
    return state
  }
  const api: BuilderApi = {
    tags, mirrors, zone, choose, preview, subdirs: name => client.specific("subdirs", { name }),
    save: async data => {
      const result = await withOverwrite(token => client.specific("build", { data, token }))
      if (!result) return false
      library.set(result)
      const row = active()
      if (row) get(row).compose.refresh()
    },
  }
  function page(tab: string, machine: Machine): JSX.Element {
    const model = get(machine)
    if (tab === "Image") return <ImagePanel model={model.resources} />
    if (tab === "Container") return <ContainerPanel model={model.resources} />
    return <ComposePanel model={model.compose} />
  }
  return {
    initialize, page, detached: tasks.detached, dirty: files.dirty,
    overlays: () => <>
      <If when={building()}><ComposeBuilder api={api} close={() => building.set(false)} /></If>
      {files.view()}{tasks.view()}
    </>,
    forget: (name: string) => machines.delete(name),
    reset: () => machines.clear(),
    load: (row: Machine, force: boolean) => void get(row).load(force),
    refresh: (tab: string, row: Machine, initial = false) => {
      if (row.state !== "running") return
      if (tab === "Compose") {
        if (!initial) void get(row).load(true, "Container")
        get(row).compose.refresh()
      } else void get(row).load(true, tab === "Dashboard" ? "All" : tab)
    },
    busy: (tab: string, name: string) => !!(tab === "Compose" ? machines.get(name)?.querying() : machines.get(name)?.loading()),
    inUse: () => building() || files.active() || tasks.active() || [...machines.values()].some(s => s.working().length > 0),
    dispose: () => { machines.clear(); tasks.dispose() },
  }
}
