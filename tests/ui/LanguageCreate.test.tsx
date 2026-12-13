import { expect, open, test } from "nsh/test"

const screenshots = ""
const base = "/private/tmp/flyenv-language/"
const dir = base + "New Site"
const picker = "id:site-new-project"
const host = "id:probe-host"
const tab = "id:site-create-tab-"
const closePicker = "id:site-create-close"
const near = (n: number, expected: number) => expect(Math.abs(n - expected)).toBeLessThanOrEqual(2)

// Independent expectations from language-create-captures.cjs and the original renderer log.
const cases = [
  { module: "node", first: "Astro", query: "v", choices: ["Vue", "VitePress", "Svelte"],
    selected: "VitePress", url: "https://vitepress.dev/", binary: "node", versions: ["24.14.0", "22.14.0"] },
  { module: "python", first: "Cookiecutter-Django", query: "uv", choices: ["uv (Modern Manager)"],
    selected: "Flask", url: "https://flask.palletsprojects.com/", binary: "python3", versions: ["3.13.3", "3.12.9"] },
  { module: "golang", first: "Buffalo", query: "Gin 1", choices: ["Gin"],
    selected: "Go (Standard)", url: "https://golang.org/", binary: "go", versions: ["1.24.1", "1.23.5"] },
]

for (const mode of ["en", "zh"]) {
  test("Language templates, reattached terminals and Site picker in " + mode, async () => {
    const dark = mode === "zh"
    const app = await open("./LanguageCreateProbe.tsx", {
      platform: "macos", width: dark ? 900 : 1200, height: 800, reducedMotion: true, colorScheme: dark ? "dark" : "light",
    })
    const shot = async (module: string, suffix = "") => {
      if (!screenshots) return
      await app.wait(300)
      await app.screenshot(screenshots + "/" + mode + "-" + module + "-create" + suffix + ".png")
    }
    const trace = () => JSON.parse(app.accessibility(host)!.label!)
    const gone = (target: string) => app.waitUntil(() => app.count(target) === 0)
    const system = dark ? "使用环境变量设定版本" : "Versions set using environment variables"
    const prefix = (module: string) => "id:" + module + "-create-"
    const done = async (id: string) => {
      await app.waitFor(id + "terminal")
      await app.press(id + "terminal")
      await app.keyboard.press("enter")
      await gone(id + "cancel")
      await app.waitFor(id + "terminal")
      expect(app.enabled(id + "confirm")).toBe(true)
    }
    await app.press("id:" + mode)
    for (const [index, row] of cases.entries()) {
      const { module, first, query, choices, selected, binary, versions } = row
      const id = prefix(module)
      const card = id + "card-"
      const suggest = id + "suggestion-"
      const search = id + "search"
      const confirm = id + "confirm"
      const term = id + "terminal"
      const bin = (v: string) => base + module + "-" + v + "/bin/" + binary
      const title = (v: string) => v + "-" + bin(v)
      await app.press("id:probe-" + module)
      await app.press("id:tab-create")
      await app.waitFor(card + first)
      if (module === "node") expect(app.texts()).toContain(".npmrc")
      if (module === "golang") expect(app.texts()).toContain("GVM")
      await app.scroll(id + "scroll", -3000)
      await shot(module)
      const rect = app.layout(card + first)!
      near(rect.x, dark ? 100 : 335)
      near(rect.y, 249)
      near(rect.width, dark ? 360.5 : 393)
      near(rect.height, 104)
      await app.press(id + "group-" + first[0])
      await gone(card + first)
      await app.press(id + "group-" + first[0])
      await app.waitFor(card + first)
      await app.type(search, query)
      for (const [i, name] of choices.entries()) {
        await app.waitFor(suggest + name)
        await app.waitFor(card + name)
        if (i) near(app.layout(suggest + name)!.y - app.layout(suggest + choices[0])!.y, i * 34)
      }
      await shot(module, "-search")
      await app.keyboard.press("escape")
      await gone(suggest + choices[0])
      expect(app.value(search)).toBe(query)
      if (module === "node") {
        near(app.layout(card + "VitePress")!.y - app.layout(card + "Svelte")!.y, 195)
        near(app.layout(card + "Vue")!.x - app.layout(card + "VitePress")!.x - rect.width, 16)
      }
      if (module === "python") await app.waitFor(id + "group-U")
      await app.hover(search)
      await app.press(id + "clear")
      await app.waitFor(card + first)
      await app.type(search, selected)
      await app.waitFor(suggest + selected)
      await app.keyboard.press("enter")
      await gone(suggest + selected)
      expect(app.value(search)).toBe(selected)
      await app.hover(card + selected)
      await app.press(id + "link-" + selected)
      expect(trace().visits).toEqual(cases.slice(0, index + 1).map(c => c.url))
      expect(app.count(id + "choose")).toBe(0)
      await app.press(card + selected)
      await app.waitFor(id + "choose")
      await app.waitUntil(() => app.value(id + "runtime-input") === title(versions[0]))
      expect(app.value(id + "version-input")).toBe("latest")
      expect(app.enabled(confirm)).toBe(false)
      near(app.layout(confirm)!.y, 418.5)
      await shot(module, "-form")
      await app.press(id + "choose")
      await app.waitUntil(() => app.texts().includes(dir))
      expect(app.enabled(confirm)).toBe(true)
      await app.press(id + "runtime-input")
      await app.waitFor("text:" + system)
      for (const v of versions) await app.waitFor("text:" + title(v))
      await shot(module, "-runtime")
      if (dark && module === "golang") {
        const option = app.layout(id + "runtime-option-" + encodeURIComponent(bin(versions[0])))!
        expect(option.x + option.width).toBeLessThanOrEqual(app.layout(id + "runtime-input")!.x)
      }
      await app.press(id + "runtime-option-" + encodeURIComponent(bin(versions[0])))
      await gone("text:" + system)
      await app.press(id + "version-input")
      await app.waitFor(id + "version-option-*")
      await app.press(id + "version-option-*")
      expect(app.value(id + "version-input")).toBe("latest")
      await app.press(confirm)
      await app.waitFor(term)
      expect(app.enabled(confirm)).toBe(false)
      near(app.layout(confirm)!.y, 658.5)
      near(app.layout(term)!.y, 181.5)
      near(app.layout(term)!.width, dark ? 623 : 848)
      near(app.layout(term)!.height, 456)
      await shot(module, "-running")
      await app.press(id + "close")
      await gone(term)
      expect(trace().closed).toHaveLength(index)
      expect(trace().stops).toEqual([])
      await app.press(card + selected)
      await app.waitFor(term)
      expect(trace().launches).toHaveLength(index + 1)
      expect(trace().launches[index]).toMatchObject({
        module, framework: selected, dir, bin: bin(versions[0]), version: "*", confirmed: true, resumeOnly: false,
      })
      await done(id)
      near(app.layout(term)!.width, dark ? 623 : 848)
      await shot(module, "-created")
      await app.press(confirm)
      await gone(term)
      expect(trace().opened).toEqual(Array(index + 1).fill(dir))
    }

    expect(trace().scans).toEqual(["node", "python", "golang"])
    expect(trace().closed).toEqual([1, 2, 3])
    expect(trace().entered).toEqual([1, 2, 3])
    expect(trace().resized).toEqual([1, 2, 3])
    await app.press(host)
    await app.waitFor(picker)
    await app.waitFor("id:php-create-card-CakePHP")
    for (const key of ["php", "node", "python", "golang"]) await app.waitFor(tab + key)
    for (const { module, selected } of cases) {
      const id = prefix(module)
      const item = id + "card-" + selected
      await app.press(tab + module)
      const inside = picker + " >> " + item
      await app.waitFor(inside)
      near(app.layout(inside)!.y, 319)
      near(app.layout(inside)!.width, 258)
      expect(app.value(picker + " >> " + id + "search")).toBe(selected)
      await shot(module, "-host")
      if (module === "node") {
        await app.press(item)
        await app.waitFor(id + "choose")
        expect(app.texts()).toContain(dir)
        await app.press(id + "runtime-input")
        await app.waitFor("text:" + system)
        await app.press("text:" + system)
        await app.press(id + "confirm")
        await app.waitFor(id + "terminal")
        expect(trace().nodeBusy).toBe(true)
        await app.press(id + "cancel")
        await app.waitFor(id + "choose")
        expect(trace().nodeBusy).toBe(false)
        expect(trace().launches[3]).toMatchObject({ module, framework: selected, dir, bin: "", version: "*" })
        expect(trace().stops).toEqual([4])
        expect(trace().opened).toHaveLength(3)
        expect(app.texts()).toContain(dir)
        await app.press(id + "cancel")
        await gone(id + "choose")
        await app.waitFor(picker)
      }
    }

    // The renderer takes the three picker shots over Go. Unmount that page
    // before selecting Go in Site so that only the Site dialog owns its PTY.
    await app.press(closePicker)
    await gone(picker)
    await app.press("id:tab-projects")
    await app.press(host)
    const go = prefix("golang")
    const selectedGo = go + "card-Go (Standard)"
    await app.waitFor(selectedGo)
    await app.press(selectedGo)
    await app.waitFor(go + "choose")
    expect(app.texts()).toContain(dir)
    await app.press(go + "confirm")
    await done(go)
    await app.press(go + "confirm")
    await gone(go + "terminal")
    await app.waitFor(picker)
    expect(trace().opened).toEqual([dir, dir, dir, dir])
    expect(trace().handoffs).toBe(0)

    // An explicit title close, including after success, never opens Finder.
    await app.press(selectedGo)
    await app.waitFor(go + "choose")
    await app.keyboard.press("escape")
    await gone(go + "choose")
    await app.waitFor(picker)
    await app.press(selectedGo)
    await app.waitFor(go + "choose")
    expect(app.texts()).toContain(dir)
    await app.press(go + "confirm")
    await done(go)
    await app.press(go + "close")
    await gone(go + "terminal")
    expect(trace().opened).toHaveLength(4)
    expect(trace().closed).toEqual([1, 2, 3, 4, 5, 6])
    await app.press(tab + "python")
    const py = prefix("python")
    await app.hover(py + "search")
    await app.press(py + "clear")
    await app.type(py + "search", "uv")
    await app.waitFor(py + "suggestion-uv (Modern Manager)")
    await app.keyboard.press("escape")
    await app.press(py + "card-uv (Modern Manager)")
    await app.waitFor(py + "choose")
    let asked = false
    app.onDialog(() => { asked = true; return dark ? "取消" : "Cancel" })
    await app.press(py + "confirm")
    await app.waitUntil(() => asked && app.enabled(py + "confirm"))
    expect(trace().launches).toHaveLength(6)
    expect(app.count(py + "terminal")).toBe(0)
    app.onDialog(() => dark ? "确定" : "Confirm")
    await app.press(py + "confirm")
    await app.waitFor(py + "terminal")
    expect(trace().launches[6].framework).toBe("uv (Modern Manager)")
    await app.press(py + "cancel")
    await app.waitFor(py + "choose")
    await app.press(py + "cancel")
    await gone(py + "choose")
    await app.press(py + "card-uv (Modern Manager)")
    await app.waitFor(py + "dismiss-error")
    expect(app.enabled(py + "confirm")).toBe(false)
    await app.press(py + "runtime-input")
    await app.press(py + "runtime-option-system")
    await app.waitUntil(() => app.enabled(py + "confirm"))
    expect(trace().launches).toHaveLength(7)
    await app.press(py + "cancel")
    await gone(py + "choose")
    expect(trace().entered).toEqual([1, 2, 3, 5, 6])
    expect(trace().handoffs).toBe(0)
    await app.press(closePicker)
    await gone(picker)
  }, 150000)
}
