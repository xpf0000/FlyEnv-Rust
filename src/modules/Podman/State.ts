import { signal } from "nsh"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { createManagedTask } from "../../components/Terminal/ManagedTask"
import { confirm } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { label } from "./lang"
import { createPanels } from "./Panels"
import type { Init, Machine, MachineForm, Operations } from "./Wire"

export const ranges = { cpus: [1, 16], memory: [512, 32768], disk: [10, 1024] } as const
export const running = (m: Machine) => m.state === "running"

export function rosettaTooOld(version: string) {
  const match = /(\d+)\.(\d+)/.exec(version)
  return !!match && (+match[1] < 5 || (+match[1] === 5 && +match[2] < 1))
}

function defaults(m?: Machine): MachineForm {
  return {
    name: m?.name ?? "", cpus: m ? m.cpus || 2 : 4, memory: m ? m.memory || 2048 : 4096,
    disk: m?.disk || 20, isDefault: false, rootful: !!m?.rootful, rosetta: !!m?.rosetta, remoteUsername: "",
  }
}

export type State = ReturnType<typeof createState>
export function createState(current: () => boolean, client: ModuleClient<Installation, Operations>, task: ReturnType<typeof createManagedTask>) {
  const data = signal<Init | undefined>(undefined)
  const loading = signal(false)
  const selected = signal("")
  const tabs = signal(new Map<string, string>())
  const tab = () => tabs().get(selected()) ?? "Dashboard"
  const machines = () => data()?.machines ?? []
  const find = (name: string) => machines().find(m => m.name === name)
  const machine = () => find(selected())
  const operations = signal<string[]>([])
  const busy = (name: string) => operations().includes(name)
  const editor = signal<"add" | "edit" | undefined>(undefined)
  const form = signal(defaults())
  const validation = signal("")
  const inspecting = signal(false)
  const submitting = signal(false)
  const blocked = () => loading() || !!editor() || task.active() || !current()
  let inspection = 0
  let pending: Promise<boolean> | undefined
  let reloadAfterAction = false
  let initialized = false

  function replace(row: Machine) {
    data.update(old => old && { ...old, machines: old.machines.map(m => m.name === row.name ? row : m) })
  }
  const panels = createPanels(client, current, machine, row => {
    const existing = find(row.name)
    if (current() && existing && running(existing) && !busy(row.name) && !loading()) replace(row)
  }, name => {
    if (selected() === name) tabs.update(old => new Map(old).set(name, "Image"))
  })

  function load(m: Machine, force: boolean) {
    panels.load(m, force)
    panels.refresh("Compose", m, true)
  }

  function refresh(force = true): Promise<boolean> {
    if (pending) return pending
    if (blocked()) return Promise.resolve(false)
    // A list requested during a start/stop could undo its successful state.
    if (operations().length) {
      reloadAfterAction = true
      return Promise.resolve(false)
    }
    loading.set(true)
    if (!initialized) {
      initialized = true
      panels.initialize()
    }
    return pending = client.specific("init", { force }).then(result => {
      if (!current()) return false
      const first = result.machines.find(running) ?? result.machines[0]
      panels.reset()
      data.set(result)
      tabs.set(new Map())
      selected.set(first?.name ?? "")
      loading.set(false)
      if (first && running(first)) load(first, force)
      return true
    }).catch(error => {
      if (current()) fail(error)
      return false
    }).finally(() => { pending = undefined; loading.set(false) })
  }

  function select(name: string) {
    const row = find(name)
    if (!row || blocked()) return
    selected.set(name)
    if (running(row) && !busy(name)) panels.load(row, false)
  }

  async function action(name: string, command: "start" | "stop" | "remove") {
    const row = find(name)
    if (!row || blocked() || busy(name)) return
    if (command !== "remove" && running(row) === (command === "start")) return
    operations.update(list => [...list, name])
    try {
      if (command === "remove" && !await confirm(label("host.warning"), label("podman.removeMachineTips"))) return
      if (!current()) return
      const ok = await client.specific("machineAction", { name, action: command, confirmed: command === "remove" })
      if (!current()) return
      if (!ok) return notify("podman.base.fail", undefined, true)
      panels.forget(name)
      if (command === "remove") {
        if (selected() === name) selected.set("")
        tabs.update(old => { const next = new Map(old); next.delete(name); return next })
        data.update(old => old && { ...old, machines: old.machines.filter(m => m.name !== name) })
      } else {
        const next = { ...row, state: command === "start" ? "running" : "stopped" }
        replace(next)
        if (running(next)) load(next, true)
      }
    } catch (error) { if (current()) fail(error) }
    finally {
      operations.update(list => list.filter(item => item !== name))
      if (reloadAfterAction && !operations().length && !editor()) {
        reloadAfterAction = false
        void refresh()
      }
    }
  }

  async function open(name?: string) {
    const row = name ? find(name) : undefined
    if (blocked() || reloadAfterAction || (name && (!row || busy(name)))) return
    validation.set("")
    form.set(defaults(row))
    editor.set(row ? "edit" : "add")
    if (!row) return
    const token = ++inspection
    inspecting.set(true)
    try {
      const latest = await client.specific("inspect", { name: row.name })
      if (current() && token === inspection && latest.name === row.name) form.set(defaults(latest))
    } catch (error) {
      // The original dialog keeps the last known resources if inspect fails.
      if (current() && token === inspection) fail(error)
    } finally { if (token === inspection) inspecting.set(false) }
  }

  function close() {
    if (submitting()) return
    inspection++
    inspecting.set(false)
    editor.set(undefined)
  }

  async function submit() {
    if (!current() || !editor() || submitting() || inspecting()) return
    const edit = editor() === "edit"
    const values = { ...form() }
    if (!edit && (!data()?.arm || rosettaTooOld(data()?.version ?? ""))) values.rosetta = false
    validation.set("")
    if (!values.name.trim()) return validation.set(label("common.label.name") + " " + label("podman.require"))
    for (const key of ["cpus", "memory", "disk"] as const) {
      if (edit && key === "disk") continue
      const [min, max] = ranges[key]
      if (!Number.isInteger(values[key]) || values[key] < min || values[key] > max) {
        const title = label(key === "cpus" ? "podman.CPU" : key === "memory" ? "podman.Memory" : "podman.DiskSize")
        return validation.set(title + " " + min + "–" + max)
      }
    }
    submitting.set(true)
    try {
      const ok = await client.specific("saveMachine", { edit, form: values })
      if (!current()) return
      if (!ok) return notify("podman.base.fail", undefined, true)
      notify("podman.base.success")
      editor.set(undefined)
      await refresh()
    } catch (error) {
      if (!current()) return
      validation.set(error instanceof Error ? error.message : label("base.fail"))
      // stop/set/start can partially succeed. Keep the draft and recover the real state.
      if (edit) {
        try {
          const latest = await client.specific("inspect", { name: values.name })
          if (current() && latest.name === values.name) replace(latest)
        } catch (inspectError) { if (current()) fail(inspectError) }
      }
    } finally { submitting.set(false) }
  }

  function install() {
    if (blocked() || !data()?.brew || data()?.version) return
    task.start(size => client.specific("openInstaller", { terminal: { ...size, confirmed: !size.resumeOnly } }),
      () => void refresh())
  }

  return {
    task, panels, refresh, install, data, loading, machines, selected, machine, select, busy, action, tab,
    changeTab: (value: string) => tabs.update(old => new Map(old).set(selected(), value)),
    editor, form, validation, open, inspecting, submitting, close, submit,
    inUse: () => blocked() || operations().length > 0 || panels.inUse(),
    dispose: () => { inspection++; panels.dispose(); task.dispose() },
  }
}
