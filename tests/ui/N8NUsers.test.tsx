import { expect, test } from "nsh/test"
import { notice } from "../../src/core/Notification"
import { createUserModel, rowActions, userStatus, type UserClient } from "../../src/modules/N8N/UserState"
import type { User, UserChange, UserSnapshot } from "../../src/modules/N8N/Wire"

const member: User = {
  id: "one", firstName: "Morgan", lastName: "Demo", email: "member@example.invalid",
  roleSlug: "global:member", disabled: false, isPending: true,
}
const owner: User = { ...member, id: "two", roleSlug: "global:owner", isPending: false }
const draft = { firstName: "", lastName: "", email: "", roleSlug: "", password: "" }

function setup(handler: (key: string, args: unknown) => Promise<unknown>, choose = async (): Promise<string | null> => null) {
  return createUserModel({ specific: handler } as UserClient, () => true, choose)
}

test("n8n user actions respect the owner restriction and disabled takes priority over pending", async () => {
  let calls = 0
  const model = setup(async key => {
    if (key === "getDataDir") return "/demo"
    if (key === "userList") return { revision: "a", rows: [owner, member] }
    calls++
    return true
  })
  await model.refresh()
  expect(rowActions(owner).join()).toBe("name,password")
  expect(rowActions(member).join()).toBe("name,password,role,disabled,delete")
  expect(userStatus(owner)).toBe("usersActive")
  expect(userStatus(member)).toBe("usersPending")
  expect(userStatus({ ...member, disabled: true })).toBe("disabled")
  model.open("delete", owner)
  expect(model.editor()).toBe(null)
  await model.toggle(owner)
  expect(calls).toBe(0)
  model.dispose()
})

test("n8n directory changes supersede stale list responses, old dialogs and a cancelled picker", async () => {
  let path = "/one"
  let resolve!: (snapshot: UserSnapshot) => void
  let reads = 0
  let writes = 0
  const model = setup(async (key, body) => {
    if (key === "getDataDir") return path
    if (key === "userList") {
      if (++reads === 2) return new Promise<UserSnapshot>(ok => { resolve = ok })
      return { revision: path, rows: [member] }
    }
    if (key === "scanDataDir") return ["/two"]
    if (key === "setDataDir") {
      path = (body as { path: string }).path
      return true
    }
    writes++
    expect((body as UserChange).revision).toBe("/two")
    return true
  })
  await model.refresh()
  model.open("name", member)
  const old = model.editor()!
  model.dismiss()
  const read = model.refresh()
  await model.pick("scan")
  resolve({ revision: "/one", rows: [owner] })
  await read
  expect(model.directory()).toBe("/two")
  expect(model.rows()[0].id).toBe(member.id)
  await model.pick("choose")
  expect(reads).toBe(3)
  model.open("name", member)
  await model.submit(old, draft)
  expect(writes).toBe(0)
  await model.submit(model.editor()!, draft)
  expect(writes).toBe(1)
  expect(reads).toBe(4)
  model.dispose()
})

test("n8n directory scan handles none, selection cancellation, failed application and successful picker", async () => {
  let path = "/one"
  let results: string[] = []
  let attempts = 0
  const model = setup(async key => {
    if (key === "getDataDir") return path
    if (key === "userList") return { revision: path, rows: [member] }
    if (key === "scanDataDir") return results
    attempts++
    return false
  }, async () => { path = "/picked"; return path })
  await model.refresh()
  await model.pick("scan")
  expect(model.choices().length).toBe(0)
  results = ["/two", "/three"]
  await model.pick("scan")
  expect(model.choices()[0]).toBe("/two")
  await model.pick("apply", "/unknown")
  model.dismiss()
  expect(attempts).toBe(0)
  await model.pick("scan")
  await model.pick("apply", "/three")
  expect(attempts).toBe(1)
  expect(model.directory()).toBe("/one")
  await model.pick("choose")
  expect(model.directory()).toBe("/picked")
  expect(model.inUse()).toBe(false)
  model.dispose()
})

test("n8n creation validates both fields and coalesces duplicate submissions until refresh", async () => {
  let writes = 0
  let finish!: (ok: boolean) => void
  let reads = 0
  const model = setup(async key => {
    if (key === "getDataDir") return "/one"
    if (key === "userList") {
      reads++
      return { revision: "one", rows: [member] }
    }
    writes++
    return new Promise<boolean>(ok => { finish = ok })
  })
  await model.refresh()
  model.open("create")
  const form = model.editor()!
  await model.submit(form, draft)
  expect(model.error()).toBe("requiredEmail")
  await model.submit(form, { ...draft, email: member.email })
  expect(model.error()).toBe("requiredPassword")
  expect(writes).toBe(0)
  const valid = { ...draft, email: member.email, roleSlug: "global:member", password: "fixture" }
  const result = model.submit(form, valid)
  model.dismiss()
  expect(!!model.editor()).toBe(true)
  await model.submit(form, valid)
  await model.refresh()
  expect(writes).toBe(1)
  expect(reads).toBe(1)
  finish(true)
  await result
  expect(model.editor()).toBe(null)
  expect(reads).toBe(2)
  model.dispose()
})

test("n8n failed edit stays open, failed deletion closes, password actions do not reload rows", async () => {
  let reads = 0
  const model = setup(async (key, body) => {
    if (key === "getDataDir") return "/one"
    if (key === "userList") {
      reads++
      return { revision: "one", rows: [member] }
    }
    const request = body as UserChange
    if (request.action === "ownerPassword") throw { code: "ownerSync" }
    return request.action === "password"
  })
  await model.refresh()
  model.open("role", member)
  await model.submit(model.editor()!, { ...draft, roleSlug: "global:admin" })
  expect(model.editor()?.mode).toBe("role")
  expect(model.error()).toBe("usersChangeRoleFailed")
  model.dismiss()
  model.open("delete", member)
  await model.submit(model.editor()!, draft)
  expect(model.editor()).toBe(null)
  model.open("password", member)
  await model.submit(model.editor()!, { ...draft, password: "fixture" })
  expect(model.editor()).toBe(null)
  model.open("ownerPassword")
  await model.submit(model.editor()!, { ...draft, password: "fixture" })
  expect(model.editor()).toBe(null)
  expect(reads).toBe(1)
  expect(notice()?.key).toBe("n8nUsers.ownerSync")
  expect(notice()?.detail).toBe(undefined)
  model.dispose()
})

test("n8n late scan cannot apply a directory after the view is released", async () => {
  let finish!: (paths: string[]) => void
  let calls = 0
  const model = setup(async key => {
    if (key === "scanDataDir") return new Promise<string[]>(ok => { finish = ok })
    calls++
    return true
  })
  const scan = model.pick("scan")
  model.unmount()
  finish(["/late"])
  await scan
  expect(calls).toBe(0)
  model.dispose()
})

test("n8n a committed status change reloads the returning page once and reports a separate read failure", async () => {
  let finish!: (ok: boolean) => void
  let reads = 0
  let writes = 0
  const model = setup(async (key, args) => {
    if (key === "getDataDir") return "/one"
    if (key === "userList") {
      if (++reads === 2) throw new Error("read failed")
      return { revision: "one", rows: [{ ...member, disabled: writes > 0 }] }
    }
    const request = args as UserChange
    expect(request.action).toBe("disabled")
    expect(request.disabled).toBe(true)
    expect(request.id).toBe(member.id)
    writes++
    return new Promise<boolean>(ok => { finish = ok })
  })
  await model.refresh()
  const request = model.toggle(model.rows()[0])
  model.unmount()
  model.mount()
  expect(reads).toBe(1)
  finish(true)
  await request
  expect(reads).toBe(2)
  expect(model.failed()).toBe(true)
  expect(model.blocked()).toBe(true)
  expect(notice()?.key).toBe("n8nUsers.usersLoadFailed")
  await model.refresh()
  expect(model.rows()[0].disabled).toBe(true)
  expect(writes).toBe(1)
  model.dispose()
})
