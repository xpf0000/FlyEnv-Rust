import { expect, open, test } from "nsh/test"
import { edit, inspect } from "../../src/modules/Minio/Directives"
import { choices, defaults, groups, names } from "../../src/modules/Minio/Fields"

test("MinIO 29 settings match effective assignments and protect other lines", () => {
  expect(names.length).toBe(29)
  expect(groups.map(g => g.title)).toEqual(["Network", "Security", "General", "Storage", "Cluster", "Performance"])
  expect(defaults.MINIO_API_OBJECT_MAX_VERSIONS).toBe("9223372036854775807")
  expect(choices.MINIO_API_LIST_QUORUM.map(o => o.value)).toEqual(["optimal", "reduced", "disk", "strict", "auto"])
  for (const name of names) {
    const added = edit("", name, defaults[name])
    expect(inspect(added).entries.get(name)?.value).toBe(defaults[name])
    expect(edit(added, name, null)).toBe("")
  }
  const keep = "# MINIO_DOMAIN=disabled\r\nMINIO_OTHER=old\r\nMINIO_DOMAIN_SUFFIX=value\r\n"
  const text = keep + "MINIO_DOMAIN=first\r\n MINIO_DOMAIN = 'a=b=c'"
  expect(inspect(text).entries.get("MINIO_DOMAIN")?.value).toBe("a=b=c")
  expect(edit(text, "MINIO_DOMAIN", "a=b=c")).toBe(text)
  expect(edit(text, "MINIO_DOMAIN", "new")).toBe(keep + 'MINIO_DOMAIN=first\r\nMINIO_DOMAIN="new"')
  expect(edit(text, "MINIO_DOMAIN", null)).toBe(keep)
  expect(edit(text, "MINIO_DOMAIN", "x\nMINIO_BROWSER=off")).toBe(text)
  expect(edit("", "MINIO_ROOT_PASSWORD", "<stored-credential>")).toBe("MINIO_ROOT_PASSWORD=<stored-credential>\n")
  expect(edit("", "MINIO_BROWSER", "off")).toBe("MINIO_BROWSER=off\n")
})

for (const mode of ["en", "zh", "plain"]) {
  test("Common settings immediately share the saved draft and remember mode " + mode, async () => {
    const app = await open("./MinioFormProbe.tsx", {
      platform: "macos", width: mode === "zh" ? 800 : 1200, height: 800,
      reducedMotion: true, colorScheme: mode === "zh" ? "dark" : "light",
    })
    const press = (id: string) => app.press("id:" + id)
    const plain = mode === "plain"
    const name = plain ? "MP_UI_BIND_ADDR" : "MINIO_CONSOLE_ADDRESS"
    const field = "id:common-" + name
    await press(mode)
    await app.waitFor("id:source")
    await press("tab-common")
    await app.waitFor(field)
    expect(app.enabled(field)).toBe(false)
    if (!plain) {
      for (const key of names) expect(app.count("id:common-" + key)).toBe(1)
      const before = app.layout("id:common-group-Security")!.y
      await press("common-group-Network")
      await app.waitUntil(() => app.layout("id:common-group-Security")!.y < before)
      await press("common-group-Network")
      await app.waitUntil(() => app.layout("id:common-group-Security")!.y === before)
    }
    await app.press("role:checkbox[" + name + "]")
    expect(app.enabled(field)).toBe(true)
    if (!plain) await app.type(field, ":19001")
    await press("tab-code")
    await press("config-save")
    await press("tab-common")
    await press("close")
    expect(app.texts()).toContain("Writes 1")
    const value = plain ? "0.0.0.0:8025" : ":19001"
    expect(app.texts()).toContain("Saved " + name + "=" + (plain ? value : '"' + value + '"') + "\n")
    await press(mode)
    await app.waitFor(field)
    expect(app.value(field)).toBe(value)
    await app.press("role:checkbox[" + name + "]")
    await press("config-save")
    await press("close")
    expect(app.texts()).toContain("Writes 2")
    expect(app.texts()).toContain("Saved ")
  })
}
