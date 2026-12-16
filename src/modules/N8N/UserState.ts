import { signal } from "nsh"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { notify } from "../../core/Notification"
import type { Operations, User, UserChange } from "./Wire"

export type UserClient = Pick<ModuleClient<Installation, Operations>, "specific">
export type UserModel = ReturnType<typeof createUserModel>
export type Edit = "create" | "name" | "password" | "ownerPassword" | "role" | "delete"
export type RowAction = Exclude<Edit, "create" | "ownerPassword"> | "disabled"
export type Editor = { mode: Edit; revision: string; user?: User }
export type Draft = Pick<UserChange, "email" | "firstName" | "lastName" | "roleSlug" | "password">

export function rowActions(row: User): RowAction[] {
  return row.roleSlug === "global:owner"
    ? ["name", "password"]
    : ["name", "password", "role", "disabled", "delete"]
}

export function userStatus(row: User) {
  return row.disabled ? "disabled" : row.isPending ? "usersPending" : "usersActive"
}

const success = {
  create: "usersCreateSuccess", name: "usersChangeNameSuccess", password: "usersResetPasswordSuccess",
  role: "usersChangeRoleSuccess", ownerPassword: "usersChangePasswordSuccess", delete: "usersDeleteSuccess",
}
const failure = {
  create: "usersCreateFailed", name: "usersChangeNameFailed", password: "usersResetPasswordFailed",
  role: "usersChangeRoleFailed", ownerPassword: "usersChangePasswordFailed", delete: "usersDeleteFailed",
  disabled: "usersToggleStatusFailed",
}

function report(key: string, bad = false) {
  notify("n8nUsers." + key, undefined, bad)
}

export function createUserModel(client: UserClient, current: () => boolean, choose: () => Promise<string | null>, externalChange: () => void = () => {}) {
  const rows = signal<User[]>([])
  const directory = signal("")
  const choices = signal<string[]>([])
  const editor = signal<Editor | null>(null)
  const error = signal("")
  const loading = signal(false)
  const failed = signal(false)
  const writing = signal(false)
  const ready = signal(false)
  const picking = signal<"scan" | "choose" | "apply" | "">("")
  const inUse = () => loading() || writing() || !!picking()
  const blocked = () => inUse() || !ready()
  let disposed = false
  let revision = ""
  let generation = 0
  let view = 0
  let reload = false
  const active = () => !disposed && current()

  function dismiss() {
    if (writing()) return
    editor.set(null)
    error.set("")
    choices.set([])
  }

  async function refresh() {
    if (!active() || writing() || picking() || editor() || choices().length) return
    const ticket = ++generation
    loading.set(true)
    failed.set(false)
    ready.set(false)
    // Users.vue starts these reads together. Reject both when superseded, and
    // only expose actions for a database whose identity we actually received.
    const [dir, list] = await Promise.allSettled([
      client.specific("getDataDir", {}), client.specific("userList", {}),
    ])
    if (!active() || ticket !== generation) return
    if (dir.status === "fulfilled") {
      if (directory() !== dir.value) rows.set([])
      directory.set(dir.value)
    } else directory.set("")
    if (list.status === "fulfilled") {
      revision = list.value.revision
      rows.set(list.value.rows)
      ready.set(dir.status === "fulfilled")
    }
    if (!ready()) {
      failed.set(true)
      report("usersLoadFailed", true)
    }
    loading.set(false)
  }

  function mount() {
    ++view
    if (writing() || picking()) reload = true
    else void refresh()
  }

  function unmount() {
    ++view
    ++generation
    loading.set(false)
    ready.set(false)
    editor.set(null)
    error.set("")
    choices.set([])
  }

  async function pick(kind: "scan" | "choose" | "apply", choice = "") {
    if (!active() || picking() || writing() || editor()) return
    if (kind === "apply" ? !choices().includes(choice) : !!choices().length) return
    choices.set([])
    picking.set(kind)
    const origin = view
    let changed = false
    try {
      if (kind === "scan") {
        const items = await client.specific("scanDataDir", {})
        if (!active() || origin !== view) return
        if (!items.length) return report("usersDataDirScanNone", true)
        if (items.length > 1) return choices.set(items)
        choice = items[0]
      }
      if (kind === "choose") {
        choice = await choose() ?? ""
        if (!choice) return
      } else if (!await client.specific("setDataDir", { path: choice })) {
        throw new Error()
      }
      if (!active()) return
      ++generation
      changed = true
      ready.set(false)
      rows.set([])
      externalChange()
      directory.set(choice)
      report("usersDataDirChanged")
    } catch {
      if (active()) notify("operationFailed", undefined, true)
    } finally {
      picking.set("")
      if (active() && (reload || (changed && origin === view))) {
        reload = false
        await refresh()
      }
    }
  }

  function open(mode: Edit, user?: User) {
    if (!active() || blocked() || editor() || choices().length) return
    if (mode === "create" || mode === "ownerPassword") {
      if (user) return
    } else if (!user || !rows().includes(user) || !rowActions(user).includes(mode)) return
    error.set("")
    editor.set({ mode, revision, user })
  }

  async function commit(action: Edit | "disabled", user?: User, draft?: Draft) {
    const origin = view
    const request: UserChange = {
      action, revision, id: user?.id ?? "", disabled: action === "disabled" && !user?.disabled,
      firstName: draft?.firstName ?? "", lastName: draft?.lastName ?? "",
      email: draft?.email ?? "", roleSlug: draft?.roleSlug ?? "", password: draft?.password ?? "",
    }
    error.set("")
    writing.set(true)
    let changed = false
    try {
      if (!await client.specific("userChange", request)) throw new Error()
      if (!active()) return
      changed = true
      editor.set(null)
      if (action === "ownerPassword") externalChange()
      report(action === "disabled" ? request.disabled ? "usersDisableSuccess" : "usersEnableSuccess" : success[action])
    } catch (reason) {
      if (!active()) return
      const partial = action === "ownerPassword" && !!reason && typeof reason === "object"
        && "code" in reason && reason.code === "ownerSync"
      const key = partial ? "ownerSync" : failure[action]
      if (partial || action === "delete") editor.set(null)
      // Never retain an error payload or a password in the notice history.
      if (editor() && origin === view) error.set(key)
      else report(key, true)
    } finally {
      writing.set(false)
      const needsList = changed && action !== "password" && action !== "ownerPassword"
      if (active() && (reload || (needsList && origin === view))) {
        reload = false
        await refresh()
      }
    }
  }

  async function submit(form: Editor, draft: Draft) {
    if (!active() || blocked() || form !== editor() || form.revision !== revision) return
    if (form.mode === "create" && !draft.email) return error.set("requiredEmail")
    if (["create", "password", "ownerPassword"].includes(form.mode) && !draft.password) {
      return error.set("requiredPassword")
    }
    await commit(form.mode, form.user, draft)
  }

  async function toggle(user: User) {
    if (!active() || blocked() || editor() || choices().length || !rows().includes(user)
      || !rowActions(user).includes("disabled")) return
    await commit("disabled", user)
  }

  return { rows, directory, choices, editor, error, loading, failed, picking, writing, inUse, blocked,
    refresh, mount, unmount, pick, dismiss, open, submit, toggle,
    dispose() { disposed = true; unmount(); rows.set([]); directory.set("") },
  }
}
