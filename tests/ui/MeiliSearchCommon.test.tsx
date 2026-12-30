import { expect, open, test } from "nsh/test"

const launch = () => open("./MeiliSearchCommonProbe.tsx", {
  platform: "macos", width: 1200, height: 900, reducedMotion: true,
})
const first = 'http_addr = "localhost:7700"'
const withPath = 'db_path = "./data.ms"|' + first

test("Meilisearch trims typed values without losing internal spaces or quoting numeric fields", async () => {
  const app = await launch()
  await app.waitFor("id:common-group-General")
  expect(app.layout("id:common-group-General")!.height).toBe(49)
  const replace = async (name: string, value: string) => {
    const id = "id:common-" + name
    if (!app.enabled(id)) await app.press("text:" + name)
    await app.paste(id, { text: "." })
    await app.keyboard.press("mod+a")
    await app.paste(id, { text: value })
  }
  await replace("db_path", "  ./a b  ")
  await app.press("id:common-group-General")
  await replace("http_addr", " 127.0.0.1:7911 ")
  await replace("http_payload_size_limit", "  120 MB  ")
  await app.press("id:common-group-Network")
  await app.press("id:common-group-Security")
  await replace("max_indexing_threads", " 7 ")
  await app.keyboard.press("mod+s")
  await app.waitFor('text:saved 1 max_indexing_threads = 7|http_payload_size_limit = "120 MB"|db_path = "./a b"|http_addr = "127.0.0.1:7911"')
})

test("Meilisearch keeps a space typed one key at a time across the delayed update", async () => {
  const app = await launch()
  await app.waitFor("id:common-group-General")
  await app.press("id:common-group-General")
  const id = "id:common-http_payload_size_limit"
  await app.press("text:http_payload_size_limit")
  await app.clear(id)
  for (const key of "100 ") await app.type(id, key)
  await app.wait(600)
  for (const key of "MB ") await app.type(id, key)
  await app.keyboard.press("mod+s")
  await app.waitFor('text:saved 1 http_payload_size_limit = "100 MB"|' + first)
})

test("Meilisearch delays common edits but save and export use the current fields", async () => {
  const app = await launch()
  await app.waitFor("id:common-group-General")
  expect(app.enabled("id:common-db_path")).toBe(false)
  await app.press("text:db_path")
  expect(app.enabled("id:common-db_path")).toBe(true)
  expect(app.shows("text:draft " + first)).toBe(true)
  await app.waitFor("text:draft " + withPath)
  await app.press("text:db_path")
  await app.press("id:config-export")
  await app.waitFor("text:export " + first)
  await app.press("text:db_path")
  await app.keyboard.press("mod+s")
  await app.waitFor("text:saved 1 " + withPath)
  await app.press("id:config-save")
  await app.wait(610)
  expect(app.shows("text:saved 1 " + withPath)).toBe(true)
  await app.press("text:db_path")
  await app.press("id:tab-code")
  await app.waitFor("text:draft " + first)
})

test("Meilisearch discards stale delayed edits and compares an import against its own baseline", async () => {
  const app = await launch()
  await app.waitFor("id:common-group-General")
  await app.press("text:db_path")
  await app.press("id:new-session")
  await app.wait(650)
  expect(app.shows('text:draft http_addr = "localhost:9600"')).toBe(true)
  await app.press("id:config-import")
  await app.waitFor('text:draft http_addr = "localhost:8800"')
  await app.press("id:config-save")
  expect(app.shows("text:saved 0 " + first)).toBe(true)
  await app.press("id:common-group-General")
  await app.press("id:common-group-Security")
  await app.press("id:common-group-General")
  await app.waitFor("id:common-db_path")
  expect(app.enabled("id:common-db_path")).toBe(false)
})
