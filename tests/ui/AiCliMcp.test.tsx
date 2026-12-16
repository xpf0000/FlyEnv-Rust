import { expect, test } from "nsh/test"
import { createMcpState, submission, transports } from "../../src/modules/AiCli/McpState"
import type { AiCliId } from "../../src/modules/AiCli/Catalog"
import type { McpItem } from "../../src/modules/AiCli/Wire"

const form = { name: " demo ", type: "http", commandOrUrl: " https://example.invalid/mcp ", token: " fixture " }
const row: McpItem = { name: "demo", type: "streamable_http", commandOrUrl: form.commandOrUrl.trim(), scope: "user" }

test("MCP transport order matches each CLI and hidden token inputs never reach the bridge", () => {
  const expected: Record<AiCliId, string> = {
    kimi: "http,sse", claudeCode: "stdio,http,sse", codex: "stdio,http",
    openCode: "local,remote", antigravity: "stdio,http", copilotCli: "stdio,http",
  }
  for (const id of Object.keys(expected) as AiCliId[]) {
    expect(transports[id].join(",")).toBe(expected[id])
    for (const type of transports[id]) {
      const args = submission(id, { ...form, type })!
      expect(args.name).toBe("demo")
      expect(args.type).toBe(type)
      expect(args.commandOrUrl).toBe(row.commandOrUrl)
      const token = id === "kimi" || (type === "http" && id !== "claudeCode")
      expect(args.token).toBe(token ? "fixture" : "")
    }
  }
  expect(!!submission("codex", { ...form, name: " " })).toBe(false)
  expect(!!submission("kimi", { ...form, commandOrUrl: " " })).toBe(false)
  expect(!!submission("openCode", form)).toBe(false)
})

function modelWith(specific: (op: string, args: unknown) => Promise<unknown>) {
  return createMcpState("codex", { specific } as Parameters<typeof createMcpState>[1], () => true)
}

test("MCP prevents simultaneous writes, refreshes after success and preserves a committed delete on read failure", async () => {
  let resolve!: (ok: boolean) => void
  let read = 0
  let writes = 0
  let payload = ""
  const model = modelWith(async (op, args) => {
    if (op === "listMcp") {
      if (++read === 1) return [row]
      throw new Error("read failed")
    }
    writes++
    payload = JSON.stringify(args)
    if (op === "addMcp") return new Promise<boolean>(done => { resolve = done })
    return true
  })
  const adding = model.add(form)
  expect(model.inUse()).toBe(true)
  await model.refresh()
  expect(read).toBe(0)
  expect(await model.add(form)).toBe(false)
  expect(writes).toBe(1)
  expect(payload).toBe(JSON.stringify(submission("codex", form)))
  resolve(true)
  expect(await adding).toBe(true)
  expect(model.rows()[0].type).toBe(row.type)
  expect(model.rows()[0].scope).toBe(row.scope)
  expect(await model.remove(row.name)).toBe(true)
  expect(payload).toBe(JSON.stringify({ name: row.name }))
  expect(read).toBe(2)
  expect(model.rows().length).toBe(0)
  expect(model.inUse()).toBe(false)
  model.dispose()
})

test("MCP rejects failed additions and drops late list responses on module disposal", async () => {
  let resolve!: (rows: McpItem[]) => void
  let reads = 0
  const model = modelWith(async op => {
    if (op === "addMcp") throw new Error("fixture")
    reads++
    return new Promise<McpItem[]>(done => { resolve = done })
  })
  expect(await model.add(form)).toBe(false)
  expect(reads).toBe(0)
  const pending = model.refresh()
  await model.refresh()
  expect(reads).toBe(1)
  model.dispose()
  resolve([row])
  await pending
  expect(model.rows().length).toBe(0)
})
