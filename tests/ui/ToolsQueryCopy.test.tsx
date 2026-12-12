import { expect, open, test } from "nsh/test"

test("each URL parameter copies its own full name or decoded value", async () => {
  const app = await open("./ToolsQueryProbe.tsx", { platform: "macos", width: 800, height: 600 })
  const key = "key 你好/&"
  const encoded = encodeURIComponent(key)
  await app.waitFor("id:url-query-name-" + encoded)
  expect(app.value("id:url-query-name-" + encoded)).toBe(key)
  expect(app.shows("label:Copy parameter name · " + key)).toBe(true)
  expect(app.shows("label:Copy parameter value · " + key)).toBe(true)
  await app.press("id:url-copy-query-name-" + encoded)
  await app.waitUntil(() => app.clipboard() === key)
  await app.press("id:url-copy-query-value-" + encoded)
  await app.waitUntil(() => app.clipboard() === "value+  ✓")
  await app.press("id:url-copy-query-value-empty")
  await app.waitUntil(() => app.clipboard() === "")
})
