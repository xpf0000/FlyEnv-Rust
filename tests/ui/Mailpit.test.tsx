import { test, expect } from "nsh/test"
import { inspect, edit } from "../../src/modules/Mailpit/Directives"
import { defaults, files, booleans } from "../../src/modules/Mailpit/Fields"

test("Mailpit common settings preserve tag prefixes, comments, duplicate precedence and embedded equals", () => {
  expect(Object.keys(defaults).length).toBe(44)
  expect(defaults.MP_BLOCK_REMOTE_CSS_AND_FONTS).toBe("false")
  expect(defaults.MP_SMTP_DISABLE_RDNS).toBe("false")
  expect(defaults.MP_UI_BIND_ADDR).toBe("0.0.0.0:8025")
  expect(files.size).toBe(12)
  expect(booleans.length).toBe(14)
  const text = "# MP_TAG=disabled\r\nMP_TAGS_TITLE_CASE=true\nMP_TAG=first\nMP_TAG=last=filter\r\nMP_OTHER=keep\n"
  expect(inspect(text).entries.get("MP_TAG")?.value).toBe("last=filter")
  expect(edit(text, "MP_TAG", "new=filter")).toBe(text.replace("last=filter", "new=filter"))
  expect(edit(text, "MP_TAG", null)).toBe("# MP_TAG=disabled\r\nMP_TAGS_TITLE_CASE=true\nMP_OTHER=keep\n")
  expect(edit(text, "MP_LABEL", "unsafe\nMP_TAG=x")).toBe(text)
  for (const name of Object.keys(defaults)) {
    const added = edit("", name, "A=B")
    expect(inspect(added).entries.get(name)?.value).toBe("A=B")
    expect(edit(added, name, null)).toBe("")
  }
})
