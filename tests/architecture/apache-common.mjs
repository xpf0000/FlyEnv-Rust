import assert from "node:assert/strict"
import { defaults, names, edit, inspect, legacySettings } from "../../src/modules/Apache/Directives.ts"

const draft = "# Timeout 33\r\nListen 127.0.0.1:18089\r\n  TIMEOUT  120  \r\nLogLevel warn\r\n"
assert.equal(inspect(draft).entries.get("Timeout").value, "120")
assert.equal(edit(draft, "Timeout", "0"), draft.replace("120", "0"))
assert.equal(edit(draft, "Timeout", "1\nInclude x"), draft)
assert.equal(edit(draft, "Timeout", null), draft.replace("  TIMEOUT  120  \r\n", ""))
for (const name of names) {
  const enabled = edit("", name, defaults[name])
  assert.equal(inspect(enabled).entries.get(name).value, defaults[name])
  assert.equal(edit(enabled, name, null), "")
  assert.equal(edit(enabled + enabled, name, null), enabled + enabled)
}
const original = 'ServerRoot "/old"\nListen 80\nLoadModule x /old/lib.so\nTimeout 98\nKeepAlive On\n<IfModule foo>\nTimeout 1\n</IfModule>\nIncludeOptional /old/*.conf'
const result = legacySettings(original, draft)
assert.equal(result.text, "KeepAlive On\r\n" + draft.replace("120", "98"))
assert.equal(result.summary, "Timeout 98\nKeepAlive On")
assert.equal(legacySettings(draft, ""), null)
assert.equal(legacySettings("ServerRoot /old", draft), false)
for (const suffix of ["\nTimeout 10", "\n<Directory />", "\n</Directory>", "\nFoo \\", "\nLimitRequestBody bad", "\n<Files a>\n</If>"])
  assert.equal(legacySettings(original + suffix, draft), false)
console.log("Apache Common, CRLF, duplicate, legacy scope and rejection checks passed")
const managed = "\n# FlyEnv managed server settings (read-only)\nPidFile \"httpd.pid\"\n<Directory />\n Require all denied\n</Directory>\n"
assert.equal(legacySettings(original, draft + managed).text, result.text + managed)
assert.equal(legacySettings(draft + managed, draft + managed), null)
assert.equal(legacySettings(draft + managed + managed, draft + managed), false)
