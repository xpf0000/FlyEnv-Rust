import assert from "node:assert/strict"
import { test } from "node:test"
import { defaults, editDirective, inspect } from "../../src/modules/Redis/CommonDirectives.ts"

test("cards edit the effective Redis directive without rewriting examples or other options", () => {
  const before = '# port 11111\r\nport 22222\r\n  PORT\t33333  \r\n# timeout 1\r\ntimeout 300\r\n'
  const parsed = inspect(before).entries
  assert.equal(parsed.get("port").value, "33333")
  assert.equal(parsed.get("timeout").value, "300")
  assert.equal(defaults.timeout, "0")
  assert.equal(editDirective(before,"port","12345"), before.replace("33333","12345"))
  assert.equal(editDirective(before,"port",null), '# port 11111\r\n# timeout 1\r\ntimeout 300\r\n')
  for (const invalid of ["", "-1", "65536", "2000\nappendonly yes"])
    assert.equal(editDirective(before,"port",invalid),before)
})

test("quoted values retain punctuation and Redis escaping", () => {
  const original = "requirepass 'test;= # value'\n"
  assert.equal(inspect(original).entries.get("requirepass").value, "test;= # value")
  // Only synthetic strings. Diagnostics should never echo the contents of credentials.
  for (const value of ["", "白 空;=", 'test"quote', "test\\folder", "it's-ok"]) {
    const next = editDirective(original,"requirepass",value)
    assert.ok(inspect(next).entries.get("requirepass")?.value === value)
    assert.ok(editDirective(next,"requirepass",value) === next)
  }
  const complex = 'requirepass "test\\x23literal"\n'
  assert.equal(inspect(complex).entries.get("requirepass").complex, true)
  assert.equal(editDirective(complex,"requirepass","new"),complex)
  assert.equal(editDirective(original,"requirepass","test\nport 1"),original)
})

test("new fields and missing terminal newline retain line ending conventions", () => {
  assert.equal(editDirective("# test\r\nport 6333","maxmemory","12mb"),"# test\r\nport 6333\r\nmaxmemory 12mb\r\n")
  assert.equal(editDirective("","databases","1"),"databases 1\n")
  assert.equal(editDirective("","maxclients","0"),"")
  assert.equal(editDirective("timeout 300","timeout",null),"")
})
