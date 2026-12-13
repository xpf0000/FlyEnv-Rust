import { expect, open, test } from "nsh/test"

const screenshots = ""
const fields = [
  "log_errors", "error_log", "display_errors", "short_open_tag", "file_uploads", "cgi.fix_pathinfo",
  "max_execution_time", "max_input_time", "memory_limit", "post_max_size", "upload_max_filesize",
  "max_file_uploads", "default_socket_timeout", "error_reporting", "date.timezone", "curl.cainfo",
  "openssl.cafile",
]
const initiallyEnabled = ["log_errors", "error_log", "display_errors", "memory_limit"]
const ca = "/service-proof/CA/cacert.pem"
const log = "/private/tmp/flyenv-php/php-error.log"
const replacement = "/private/tmp/flyenv-php/trust store.pem"
const field = (name: string) => "id:common-" + name
const control = (name: string) => ["log_errors", "display_errors", "short_open_tag", "file_uploads", "cgi.fix_pathinfo"].includes(name)
  ? "role:combobox[" + name + "]" : field(name)
const box = (name: string) => "role:checkbox[" + name + "]"

async function launch(mode: string) {
  const dark = mode === "zh"
  const app = await open("./PhpCommonProbe.tsx", {
    platform: "macos", width: dark ? 900 : 1200, height: 800,
    reducedMotion: true, colorScheme: dark ? "dark" : "light",
  })
  const press = (name: string) => app.press("id:" + name)
  const close = async () => {
    await press("php-close-panel")
    await app.waitFor("id:fpm")
  }
  const shot = async (suffix = "") => {
    if (screenshots) {
      await app.wait(250)
      await app.screenshot(screenshots + "/" + mode + "-php-common" + suffix + ".png")
    }
  }
  await press(mode)
  await app.waitFor("id:php-ini-editor")
  expect(app.enabled("id:config-default")).toBe(false)
  await press("tab-common")
  await app.waitFor(field("log_errors"))
  return { app, press, close, shot }
}

for (const mode of ["en", "zh"]) {
  test("PHP common fields share the row draft and mode with the ini source in " + mode, async () => {
    const zh = mode === "zh"
    const { app, press, close, shot } = await launch(mode)
    const first = app.layout(field("log_errors"))!
    const secondRow = app.layout(field(zh ? "display_errors" : "short_open_tag"))!
    expect(Math.abs(first.width - (zh ? 279.5 : 242))).toBeLessThanOrEqual(1)
    expect(Math.abs(secondRow.y - first.y - 159)).toBeLessThanOrEqual(1)
    expect(app.layout("id:tab-common")!.width).toBe(42)
    for (const name of fields) {
      expect(app.count(field(name))).toBe(1)
      expect([name, app.enabled(control(name))]).toEqual([name, initiallyEnabled.includes(name)])
    }
    expect(app.enabled(field("browse-error_log"))).toBe(true)
    expect(app.enabled(field("browse-curl.cainfo"))).toBe(false)
    expect(app.enabled(field("browse-openssl.cafile"))).toBe(false)
    await shot()
    await app.press(field("log_errors"))
    await shot("-select")
    await app.press("role:option[Off]")
    await app.press(box("display_errors"))
    await app.press(box("cgi.fix_pathinfo"))
    expect(app.enabled(control("display_errors"))).toBe(false)
    expect(app.enabled(control("cgi.fix_pathinfo"))).toBe(true)
    if (zh) await app.scroll(field("max_execution_time"), 240)
    await app.clear(field("memory_limit"))
    await app.paste(field("memory_limit"), { text: " 240M " })
    // No wait after the input event. The original 500 ms watcher missed this save.
    await press("config-save")
    await close()
    const text = "[PHP]\nlog_errors = Off\nerror_log = " + log +
      "\nmemory_limit = 240M\n[PHP-CGI]\ncgi.fix_pathinfo = 1\n"
    expect(app.texts()).toContain("Writes 1/0")
    expect(app.texts()).toContain("Saved " + text)

    await press(mode)
    await app.waitFor(field("log_errors"))
    await app.scroll(field("max_input_time"), 3000)
    await app.press(box("curl.cainfo"))
    await app.press(field("browse-curl.cainfo"))
    expect(app.value(field("curl.cainfo"))).toBe(ca)
    await app.press(field("browse-curl.cainfo"))
    await app.waitUntil(() => app.value(field("curl.cainfo")) === replacement)
    await shot("-bottom")
    await press("tab-code")
    await app.waitFor("id:php-ini-editor")
    await shot("-draft")
    await press("config-save")
    await press("tab-common")
    await app.waitFor(field("log_errors"))
    await close()
    expect(app.texts()).toContain("Writes 2/0")
    expect(app.texts()).toContain("Paths " + ca + "|" + ca)
    expect(app.texts()).toContain("Saved " + text + '[curl]\ncurl.cainfo = "' + replacement + '"\n')

    await press("fpm")
    await app.waitFor("id:php-fpm-editor")
    expect(app.count("id:tab-common")).toBe(0)
    expect(app.enabled("id:config-default")).toBe(true)
    await press("config-default")
    await shot("-fpm-default")
    await close()
    expect(app.texts().some(s => s.startsWith("Pool ") && s.includes("phpwebstudy-php-cgi-84.sock"))).toBe(true)
    expect(app.texts()).toContain("Writes 2/0")
    await press(mode)
    await app.waitFor(field("log_errors"))
    if (zh) await app.scroll(field("max_execution_time"), 240)
    expect(app.value(field("memory_limit"))).toBe("240M")
  })
}

test("a late file choice cannot overwrite an imported or unmounted PHP draft", async () => {
  const { app, press, close } = await launch("en")
  const browse = field("browse-error_log")
  await app.press(browse)
  expect(app.enabled(browse)).toBe(false)
  // Import replaces the edit session, but leaves the path itself unchanged.
  await press("config-import")
  await app.waitUntil(() => app.value(field("memory_limit")) === "384M")
  await app.press("label:Show configuration in folder")
  await app.waitUntil(() => app.enabled(browse))
  expect(app.value(field("error_log"))).toBe(log)
  await app.press(browse)
  await close()
  await press("finish")
  expect(app.texts()).toContain("Paths " + log + "|" + log)
  expect(app.texts()).toContain("Writes 0/0")
  await press("en")
  await app.waitFor(field("error_log"))
  expect(app.value(field("error_log"))).toBe(log)
  expect(app.value(field("memory_limit"))).toBe("384M")
})
