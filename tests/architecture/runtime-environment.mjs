import assert from "node:assert/strict"
import { test } from "node:test"
import { inDesktopEnvironment } from "../../src/components/LanguageProjects/RuntimeEnvironment.ts"

test("macOS desktop choices use the original five installation identities", () => {
  const root = "/Tools/Node 24"
  const item = { bin: root + "/libexec/node", installDir: root + "/" }
  for (const path of [item.bin, root + "/libexec", root, root + "/bin", root + "/sbin"]) {
    assert.equal(inDesktopEnvironment(item, ["/unrelated", path]), true, path)
  }
  assert.equal(inDesktopEnvironment(item, []), false)
  for (const path of ["/Tools", root + ".1", root + "/binary", root + "/libexec/node2"]) {
    assert.equal(inDesktopEnvironment(item, [path]), false, path)
  }
})

test("an environment choice is independent of inherited PATH and selection", () => {
  const bin = "/Tools/python/bin/python3.12"
  const item = { bin, installDir: "/Tools/python", inEnvironment: true, inPath: true }
  assert.equal(inDesktopEnvironment(item, [bin]), true)
  assert.equal(inDesktopEnvironment(item, ["/Tools/python/bin/python3.11"]), false)
  assert.equal(inDesktopEnvironment({ ...item, inEnvironment: false, inPath: false }, [bin]), true)
})
