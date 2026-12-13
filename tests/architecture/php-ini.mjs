import assert from "node:assert/strict"
import { inspect, edit, names, defaults } from "../../src/modules/PHP/Ini.ts"

const source = [
  "; memory_limit = 32M",
  "short_open_tag=Off",
  "[PHP]",
  "memory_limit_extra = 0",
  "  memory_limit  = 128M  ; note",
  'error_log = "/tmp/php ; test=a.log" ; user',
  "log_errors = Off",
  "log_errors = On",
  "[Date]",
  "date.timezone = UTC",
  "[PATH=/var]",
  "memory_limit = 16M",
  "",
].join("\r\n")
const get = (text, key) => inspect(text).entries.get(key)?.value
assert.equal(names.length, 17)
assert.equal(get(source, "error_log"), "/tmp/php ; test=a.log")
assert.equal(get(source, "memory_limit"), "128M")
assert.equal(get(source, "log_errors"), "On")
assert.equal(get(source, "short_open_tag"), "Off")
assert.equal(edit(source, "memory_limit", "64M"), source.replace("128M", "64M"))
assert.equal(edit(source, "date.timezone", "PRC"), source.replace("UTC", "PRC"))
assert.equal(edit(source, "error_log", "/a;b.log"), source.replace("/tmp/php ; test=a.log", "/a;b.log"))
assert.equal(get(edit(source, "log_errors", null), "log_errors"), undefined)
assert.equal(edit(source, "error_reporting", "E_ALL\nother=1"), source)
assert.equal(edit(source, "error_log", 'a"b'), source)
assert.match(edit(source, "cgi.fix_pathinfo", "1"), /\[PHP-CGI\]\r\ncgi.fix_pathinfo = 1\r\n/)
assert.equal(edit("[PHP]", "file_uploads", "Off"), "[PHP]\nfile_uploads = Off\n")
assert.equal(edit("[PHP]\nerror_log =\n", "error_log", "/path"), '[PHP]\nerror_log = "/path"\n')
assert.equal(edit("memory_limit=1M", "memory_limit", null), "")
const values = defaults("/ca/cacert.pem")
for (const key of names) {
  const ini = edit("", key, values[key])
  assert.equal(get(ini, key), values[key])
  assert.equal(get(edit(ini, key, null), key), undefined)
}
const other = "[PHP]\r\nerror_log = \"mine.log\"  ; keep this note\r\n[other]\r\nerror_log = their.log\r\n"
const disabled = edit(other, "error_log", null)
assert.equal(disabled, "[PHP]\r\n; keep this note\r\n[other]\r\nerror_log = their.log\r\n")
assert.equal(get(disabled, "error_log"), undefined)
assert.equal(get(edit(disabled, "error_log", "new.log"), "error_log"), "new.log")
console.log("PASS PHP common setting defaults, exact directives, scoped edits and file paths")
