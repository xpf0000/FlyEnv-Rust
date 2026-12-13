import assert from "node:assert/strict"
import {targetRows, versionRows} from "../../src/modules/Rust/RustupRows.ts"

const releases = [
  {version: "1.86.0"},
  {version: "1.85.0"},
  {version: "1.84.0"},
  {version: "1.85.0"},
]
const toolchains = [
  {id: "1.84.0-aarch64-apple-darwin", name: "1.84.0", version: "1.84.0", isDefault: false},
  {id: "1.85.0-aarch64-apple-darwin", name: "1.85.0", version: "1.85.0", isDefault: false},
  {id: "stable-aarch64-apple-darwin", name: "stable", version: "1.85.0", isDefault: true},
  {id: "local", name: "local", version: "1.90.0-dev", isDefault: false},
]

const merged = versionRows(releases, toolchains, "")
assert.deepEqual(merged.map(row => row.key), ["1.85.0", "1.84.0", "1.85.0-1", "1.86.0"])
assert.deepEqual(merged.map(row => row.isDefault), [true, false, true, false])
assert.equal(merged[0].toolchain.id, toolchains[1].id)
assert.deepEqual(versionRows(releases, toolchains, " 1.8 ").map(row => row.version), releases.map(row => row.version))
assert.deepEqual(versionRows(releases, toolchains, "1.90"), [])
assert.equal(versionRows(releases, toolchains.filter(row => !row.isDefault), "1.84")[0].toolchain.id, toolchains[0].id)

const targets = [
  {name: "wasm32-unknown-unknown", installed: false},
  {name: "aarch64-apple-darwin", installed: true},
  {name: "x86_64-apple-darwin", installed: false},
]
assert.deepEqual(targetRows(targets, "").map(row => row.name), [
  "aarch64-apple-darwin", "wasm32-unknown-unknown", "x86_64-apple-darwin",
])
assert.deepEqual(targetRows(targets, " wasm "), [targets[0]])
assert.deepEqual(targetRows(targets, "darwin"), targets.slice(1))
assert.equal(targets[0].name, "wasm32-unknown-unknown")
