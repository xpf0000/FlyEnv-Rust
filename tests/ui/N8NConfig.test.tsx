import { expect, test } from "nsh/test"
import { ConfigDocument, readSettings, resetDatabase } from "../../src/modules/N8N/ConfigState"

async function editor(text: string) {
  const saved: string[] = []
  const document = new ConfigDocument({
    read: async () => ({ path: "n8n.env", revision: "v1", text }),
    save: async (text, revision) => {
      saved.push(revision + ":" + text)
      return { path: "n8n.env", revision: "v2", text }
    },
    discard: async () => false,
    fail: error => { throw error },
    saved() {},
  })
  await document.load()
  document.sync()
  return { document, saved }
}

test("n8n shows thirteen settings, distinguishes comments and exact keys and keeps literal values", () => {
  const rows = readSettings('# N8N_PORT=1\r\nN8N_PORT_OTHER=2\r\nWEBHOOK_URL="https://example.invalid/a?x=a=="\r\nN8N_HOST=local\nN8N_HOST=last')
  expect(rows.length).toBe(13)
  expect(rows[0].enabled).toBe(false)
  expect(rows[0].value).toBe("5678")
  expect(rows[1].value).toBe("local")
  expect(rows[7].value).toBe("https://example.invalid/a?x=a==")
  expect(rows[12].name).toBe("N8N_METRICS")
})

test("n8n immediate save flushes the final field values and preserves unrelated comments and keys", async () => {
  const { document, saved } = await editor("# keep\r\nN8N_PORT_OTHER=12\r\n# N8N_PORT=42\r\n# N8N_HOST=local\r\n")
  document.update("N8N_PORT", { enabled: true })
  document.update("N8N_PORT", { value: "9" })
  document.update("N8N_PORT", { value: "9000" })
  document.update("WEBHOOK_URL", { enabled: true })
  document.update("WEBHOOK_URL", { value: 'https://example.invalid/$&?value=z==' })
  expect(document.dirty()).toBe(true)
  expect(document.pending()).toBe(true)
  await document.save()
  expect(saved[0]).toBe('v1:WEBHOOK_URL="https://example.invalid/$&?value=z=="\n# keep\nN8N_PORT_OTHER=12\nN8N_PORT=9000\n# N8N_HOST=local\n')
  expect(document.dirty()).toBe(false)
  document.update("N8N_PORT", { enabled: false })
  document.flush()
  expect(document.draft().includes("N8N_PORT=")).toBe(false)
  expect(document.draft().includes("N8N_PORT_OTHER=12")).toBe(true)
  await document.load()
  expect(document.dirty()).toBe(true)
  expect(document.draft().includes("N8N_PORT=")).toBe(false)
})

test("n8n replacement and cancellation invalidate outstanding conversions", async () => {
  const { document } = await editor("N8N_PORT=1234")
  document.update("N8N_PORT", { value: "5\nN8N_HOST=ignored" })
  expect(document.pending()).toBe(false)
  document.update("N8N_PORT", { value: "9000" })
  document.replaceDraft("N8N_PORT=1234")
  document.flush()
  document.sync()
  expect(document.rows()[0].value).toBe("1234")
  document.update("N8N_PORT", { value: "7777" })
  document.cancel()
  document.flush()
  expect(document.draft()).toBe("N8N_PORT=1234")
  expect(document.dirty()).toBe(false)
})

test("n8n reset submits exactly the confirmed target, never a cancelled or stale one", async () => {
  const target = '{"path":"/private/tmp/n8n test","identity":"revision"}'
  const deleted: string[] = []
  let active = true
  const actions = {
    target: async () => target,
    active: () => active,
    confirm: async (path: string) => path === "/private/tmp/n8n test",
    remove: async (value: string) => { deleted.push(value); return true },
  }
  expect(await resetDatabase({ ...actions, confirm: async () => false })).toBe(false)
  expect(await resetDatabase({ ...actions, confirm: async () => { active = false; return true } })).toBe(false)
  active = true
  expect(deleted.length).toBe(0)
  expect(await resetDatabase(actions)).toBe(true)
  expect(deleted.join(",")).toBe(target)
  let failures = 0
  try { await resetDatabase({ ...actions, target: async () => '{}' }) } catch { failures++ }
  try { await resetDatabase({ ...actions, remove: async () => false }) } catch { failures++ }
  expect(failures).toBe(2)
  expect(deleted.length).toBe(1)
})

test("n8n failed revision check keeps the changed form and original file revision for recovery", async () => {
  let failed = false
  const document = new ConfigDocument({
    read: async () => ({ path: "n8n.env", revision: "a", text: "N8N_HOST=local" }),
    save: async () => { throw Error("conflict") },
    discard: async () => false,
    fail: () => { failed = true },
    saved: () => { throw Error("unexpected save") },
  })
  await document.load()
  document.sync()
  document.update("N8N_HOST", { value: "staged" })
  await document.save()
  expect(failed).toBe(true)
  expect(document.draft()).toBe("N8N_HOST=staged")
  expect(document.file()?.revision).toBe("a")
  expect(document.dirty()).toBe(true)
  expect(document.saving()).toBe(false)
})
