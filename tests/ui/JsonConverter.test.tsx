import { expect, open, test } from "nsh/test"

const input = "id:json-converter-input"
const output = "id:json-converter-output"

for (const width of [800, 1200]) {
  test(`JSON Converter preserves both editors and editable tab output at ${width}px`, async () => {
    const app = await open("./JsonConverterProbe.tsx", { platform: "macos", width, height: 800 })
    await app.waitFor("id:json-converter-page")
    await app.waitFor(input)
    await app.waitFor(output)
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
    await replace(input, '{"z":1,"a":{"y":2,"b":3}}')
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
