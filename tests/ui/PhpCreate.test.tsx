import { expect, open, test } from "nsh/test"

const screenshots = ""
const root = "/private/tmp/flyenv-php/"
const dir = root + "New Site"
const php84 = root + "php-8.4.23/bin/php84"
const php83 = root + "php-8.3.32/bin/php"
const composer = root + "composer-2.8.7/composer.phar"
const older = root + "composer-2.7.9/composer.phar"
const id = "id:php-create-"
const card = id + "card-"
const search = id + "search"
const suggest = id + "suggestion-"
const confirm = id + "confirm"
const term = id + "terminal"
const near = (actual: number, expected: number) => expect(Math.abs(actual - expected)).toBeLessThanOrEqual(2)

for (const mode of ["en", "zh"]) {
  test("PHP template search, reattachment, retry and site drafts in " + mode, async () => {
    const dark = mode === "zh"
    const app = await open("./PhpCreateProbe.tsx", {
      platform: "macos", width: dark ? 900 : 1200, height: 800, reducedMotion: true, colorScheme: dark ? "dark" : "light",
    })
    const shot = async (suffix = "") => {
      if (!screenshots) return
      await app.wait(300)
      await app.screenshot(screenshots + "/" + mode + "-php-create" + suffix + ".png")
    }
    const trace = () => JSON.parse(app.accessibility("id:probe-host")!.label!)
    const gone = (target: string) => app.waitUntil(() => !app.count(target))
    const filter = async (text: string, name: string) => {
      await app.clear(search)
      await app.type(search, text)
      await app.waitFor(suggest + name)
      await app.keyboard.press("enter")
      await gone(suggest + name)
      await app.waitFor(card + name)
      expect(app.value(search)).toBe(name)
    }
    const choose = async (field: string, text: string, capture = "") => {
      await app.press(id + field + "-input")
      await app.waitFor("text:" + text)
      if (field === "php") {
        await app.waitFor("text:8.4.23-" + php84)
        await app.waitFor("text:8.3.32-" + php83)
        await app.waitFor("text:8.2.0-" + root + "php-8.2.0/bin/php")
        await app.waitFor("text:" + (dark ? "使用环境变量设定版本" : "Versions set using environment variables"))
      }
      if (capture) await shot(capture)
      await app.press("text:" + text)
      await app.waitUntil(() => app.value(id + field + "-input") === text)
    }
    const begin = async (name: string, first = false) => {
      await app.press(card + name)
      await app.waitFor(id + "choose")
      expect(app.enabled(confirm)).toBe(false)
      if (first) await shot("-form")
      await app.press(id + "choose")
      await app.waitUntil(() => app.texts().includes(dir))
      expect(app.enabled(confirm)).toBe(false)
    }
    const handoff = async () => {
      await app.waitFor("text:" + (dark ? "创建站点" : "Create Host"))
      await app.press(confirm)
      await gone(confirm)
    }

    await app.press("id:" + mode)
    await app.press("id:tab-create")
    await app.waitFor(card + "CakePHP")
    await shot()
    const first = app.layout(card + "CakePHP")!
    near(first.x, dark ? 100 : 335)
    near(first.y, 249)
    near(first.width, dark ? 360.5 : 393)
    near(first.height, 104)
    near(app.layout(card + "ClassicPress")!.x - first.x - first.width, 16)
    near(app.layout(card + "Laravel")!.y, 564)
    await app.hover(card + "CakePHP")
    await app.press(id + "link-CakePHP")
    expect(app.count(id + "choose")).toBe(0)
    expect(trace().visits).toEqual(["https://packagist.org/packages/cakephp/app"])
    await app.press(id + "group-C")
    await gone(card + "CakePHP")
    await app.press(id + "group-C")
    await app.waitFor(card + "CakePHP")
    await app.type(search, "pHp")
    await app.waitFor(suggest + "ThinkPHP")
    await app.waitFor(suggest + "CakePHP")
    near(app.layout(suggest + "CakePHP")!.y - app.layout(suggest + "ThinkPHP")!.y, 34)
    await shot("-search")
    await app.keyboard.press("escape")
    await gone(suggest + "ThinkPHP")
    expect(app.value(search)).toBe("pHp")
    near(app.layout(card + "ThinkPHP")!.y - app.layout(card + "CakePHP")!.y, 195)
    await app.hover(search)
    await app.press(id + "clear")
    await app.waitFor(card + "ClassicPress")
    await filter("laravel 12", "Laravel")
    await begin("Laravel", true)
    await choose("php", "8.4.23-" + php84, "-php")
    await app.press(id + "close")
    await gone(confirm)
    await app.press(card + "Laravel")
    await app.waitUntil(() => app.texts().includes(dir))
    await app.waitUntil(() => app.value(id + "php-input") === "8.4.23-" + php84)
    await choose("composer", "2.8.7-" + composer)
    await choose("version", "laravel 12", "-framework")
    await app.press(confirm)
    await app.waitFor(term)
    expect(app.enabled(confirm)).toBe(false)
    await shot("-running")
    await app.press(id + "close")
    await gone(term)
    expect(trace().scans).toEqual(["php", "composer", "php", "composer"])
    expect(trace().launches).toHaveLength(1)
    expect(trace().closed).toEqual([])
    await app.press(card + "Laravel")
    await app.waitFor(term)
    await app.waitFor("text:Project entry already exists: .env")
    await shot("-failed")
    await app.press(confirm)
    await app.waitFor("text:" + (dark ? "创建站点" : "Create Host"))
    await shot("-created")
    await handoff()
    const retry = trace()
    expect(retry.launches).toHaveLength(1)
    expect(retry.launches[0]).toMatchObject({
      dir, framework: "Laravel", php: php84, composer, version: "12.*", confirmed: true, resumeOnly: false,
    })
    expect(retry.retries[0]).toEqual(retry.launches[0])
    expect(retry.hosts[0].root).toBe(dir + "/public")
    expect(retry.hosts[0].nginxRewrite).toMatch("$is_args$query_string")

    await filter("WordPress", "WordPress")
    await begin("WordPress")
    await choose("version", "wordpress 6")
    await app.press(confirm)
    await handoff()
    expect(trace().launches[1]).toMatchObject({ dir, framework: "WordPress", php: "", composer: "", version: "6.*" })
    expect(trace().hosts[1].root).toBe(dir + "/wordpress")
    expect(trace().hosts[1].nginxRewrite).toMatch("wp-admin")
    await begin("WordPress")
    await choose("php", "8.3.32-" + php83)
    await choose("version", "wordpress latest")
    await app.press(confirm)
    await app.waitFor(term)
    await app.press(id + "cancel")
    await gone(confirm)
    expect(trace().launches[2]).toMatchObject({ php: php83, composer: "", version: "*" })
    expect(trace().stops).toEqual([3])
    expect(trace().closed).toEqual([1, 2, 3])
    expect(trace().hosts).toHaveLength(2)

    await filter("CodeIgniter", "CodeIgniter")
    await begin("CodeIgniter")
    await choose("composer", "2.7.9-" + older)
    await choose("version", "codeIgniter latest")
    await app.press(confirm)
    await handoff()
    expect(trace().launches[3]).toMatchObject({ php: "", composer: older, version: "*", framework: "CodeIgniter" })
    expect(trace().hosts[2]).toEqual({ root: dir, nginxRewrite: "" })
    expect(trace().closed).toEqual([1, 2, 3, 4])
    await filter("WordPress", "WordPress")
    await app.press("id:probe-host")
    await app.waitFor("id:site-new-project")
    await app.waitFor(card + "WordPress")
    expect(app.count(card + "WordPress")).toBe(2)
    expect(app.count(card + "CakePHP")).toBe(0)
    await shot("-host")
    await app.press("id:site-create-close")
    await gone("id:site-new-project")
  }, 60000)
}
