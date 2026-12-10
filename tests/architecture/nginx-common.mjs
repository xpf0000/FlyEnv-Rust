import assert from "node:assert/strict"
import { editDirective, inspect, names } from "../../src/modules/Nginx/CommonDirectives.ts"

const raw = '# http {\nevents {}\nhttp {\n    gzip off; # keep\n    server { gzip on; set $a "}"; }\n}\n'
assert.equal(names.length, 9)
assert.equal(inspect(raw).entries.get("gzip").value, "off")
assert.equal(editDirective(raw, "gzip", "on"), raw.replace("gzip off", "gzip on"))
assert.equal(editDirective(raw, "gzip", null), raw.replace("gzip off;", ""))
const added = editDirective(raw, "keepalive_timeout", "60")
assert.equal(inspect(added).entries.get("keepalive_timeout").value, "60")
assert.equal(editDirective(added, "keepalive_timeout", null), raw)
const emptied = editDirective(added, "keepalive_timeout", "")
assert.equal(emptied, added)
const fragment = "http {\n add_header Link https://example.invalid/#fragment;\n gzip off;\n}"
assert.equal(editDirective(fragment, "gzip", "on"), fragment.replace("gzip off", "gzip on"))
for (const complex of ['gzip "off";', "gzip off; gzip on;", "gzip\n off;", "gzip $var;"]) {
  const document = 'http { ' + complex + ' }'
  assert.equal(editDirective(document, "gzip", "on"), document)
}
for (const document of ["", "events {}", "http {", "http {} http {}", 'http { set $x "oops; }']) {
  assert.equal(editDirective(document, "gzip", "on"), document)
}
assert.equal(editDirective(raw, "gzip", "on; include other"), raw)
console.log("Nginx common directive editing assertions passed")
