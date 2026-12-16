import { expect, test } from "nsh/test"
import { createVersionList } from "../../src/modules/N8N/ManagerState"

const row = { version: "2.3.0", mVersion: "2.3", url: "https://www.npmjs.com/package/n8n/v/2.3.0" }

test("n8n versions await the installed scan, merge duplicate fetches and compare full versions", async () => {
  let release!: () => void
  const local = new Promise<void>(resolve => { release = resolve })
  let calls = 0
  let installed = ["2.3.1"]
  const state = createVersionList({
    current: () => true, busy: () => false, installed: () => installed,
    ensureInstalled: () => local,
    fetch: async () => { calls++; return [row] },
    fail(error) { throw error },
  })
  const first = state.load()
  await state.load(true)
  expect(state.fetching()).toBe(true)
  expect(calls).toBe(0)
  release()
  await first
  await state.load()
  expect(calls).toBe(1)
  expect(state.installed(row.version)).toBe(false)
  installed = ["2.3.0"]
  expect(state.installed(row.version)).toBe(true)
  const next = state.load(true)
  expect(state.versions().length).toBe(0)
  await next
  expect(calls).toBe(2)
})

test("n8n retries empty catalogs and ignores a response after release", async () => {
  let release!: (value: typeof row[]) => void
  let current = true
  let busy = true
  let calls = 0
  const state = createVersionList({
    current: () => current, busy: () => busy, installed: () => [],
    ensureInstalled: async () => {},
    fetch: async () => ++calls === 1 ? [] : new Promise(resolve => { release = resolve }),
    fail(error) { throw error },
  })
  await state.load(true)
  expect(calls).toBe(0)
  busy = false
  await state.load()
  expect(state.fetching()).toBe(false)
  const next = state.load()
  await Promise.resolve()
  expect(calls).toBe(2)
  current = false
  release([row])
  await next
  expect(state.versions().length).toBe(0)
})

test("n8n can load npm versions if the local scan fails", async () => {
  let failed = 0
  const state = createVersionList({
    current: () => true, busy: () => false, installed: () => [],
    ensureInstalled: async () => { throw new Error("scan") },
    fetch: async () => [row],
    fail() { failed++ },
  })
  await state.load()
  expect(failed).toBe(1)
  expect(state.versions()[0].version).toBe(row.version)
  expect(state.fetching()).toBe(false)
})
