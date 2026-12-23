import { expect, open, test } from "nsh/test"

const input = "id:json-converter-input"
const output = "id:json-converter-output"
const prettyJson = '{\n  "z": 1,\n  "a": { "y": 2, "b": 3 }\n}'
const minifiedJson = '{"z":1,"a":{"y":2,"b":3}}'

for (const width of [800, 1200]) {
  test(`JSON Converter preserves both editors and editable tab output at ${width}px`, async () => {
    const app = await open("./JsonConverterProbe.tsx", { platform: "macos", width, height: 800 })
    await app.waitFor("id:json-converter-page")
    await app.waitFor(input)
    await app.waitFor(output)
    await app.press("id:json-converter-target")
    await app.waitFor("id:json-converter-target-search")
    await app.waitFor("role:option[JSON Minify]")
    await app.keyboard.press("Escape")
    const replace = async (id: string, text: string) => {
      await app.paste(id, { text: " " })
      await app.keyboard.press("mod+a")
      if (text) await app.paste(id, { text })
      else await app.keyboard.press("backspace")
    }
    for (const selector of [input, output, "id:json-converter-save"]) {
      const frame = app.layout(selector)
      expect(frame?.clipped).toBe(false)
      expect((frame?.width ?? 0) > 0).toBe(true)
    }
    await replace(input, prettyJson)
    await app.waitUntil(() => app.texts().includes('    "z": 1,'))
    await app.press("id:json-converter-target")
    await app.press("role:option[JSON Minify]")
    await app.waitUntil(() => app.value(output) === minifiedJson)
    expect(app.value(input)).toBe(prettyJson)
    expect(app.enabled(output)).toBe(true)
    await replace(output, "edited minified output")
    expect(app.value(output)).toBe("edited minified output")
    await app.press("id:json-converter-target")
    await app.press("role:option[JSON]")
    await app.waitUntil(() => app.texts().includes('    "z": 1,'))
    await app.press("id:json-converter-sort-asc")
    await app.waitUntil(() => app.texts().includes('        "b": 3,'))
    await replace(input, '{"z":1,"a":2}')
    await app.waitUntil(() => app.texts().includes('    "z": 1,'))
    expect(app.enabled(output)).toBe(true)
    await replace(output, "manually edited")
    await app.press("id:json-converter-save")
    await app.waitUntil(() => app.texts().includes("json-converter.json\nmanually edited"))
    await app.press("id:json-converter-add-tab")
    await replace(input, '{"second":true}')
    await app.waitUntil(() => app.texts().includes('    "second": true'))
    await app.press("id:json-converter-tab-tab-1")
    await app.waitUntil(() => app.texts().includes("manually edited"))
    await app.press("id:json-converter-tab-tab-2")
    await app.press("id:fixture-empty-import")
    await app.press("id:json-converter-open")
    await app.waitUntil(() => app.texts().includes("Unidentified"))
    expect(app.texts()).toContain("Parse failed")
    await replace(input, '{"slow":true}')
    await replace(input, '{"fresh":true}')
    await app.waitUntil(() => app.texts().includes('    "fresh": true'))
    await app.press("id:fixture-finish-slow")
    expect(app.texts()).toContain('    "fresh": true')
    await app.press("id:json-converter-remove-tab-tab-2")
    await app.waitUntil(() => app.texts().includes("manually edited"))
  })
}

test("JSON Converter keeps an explicitly saved 720px split", async () => {
  const app = await open("./JsonConverterProbe.tsx", { platform: "macos", width: 2400, height: 800 })
  await app.waitFor("id:json-converter-page")
  await app.waitFor("Default 720")
  const currentWidth = app.layout("id:json-converter-input")?.width ?? 0
  await app.drag("id:json-converter-splitter", { x: 710 - currentWidth })
  await app.waitFor("Saved 720")
  expect(Math.abs((app.layout("id:json-converter-input")?.width ?? 0) - 720) <= 1).toBe(true)
})
