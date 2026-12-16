// Port the removed 043533fa model-size-color-test and the live Vue tree watcher.
import assert from "node:assert/strict"
import { modelColor, filterModels } from "../../src/modules/Ollama/ModelSize.ts"
const color = (size, vramMib = 1024) => modelColor(size, { ramMib: 8192, vramMib })
for (const [size, expected] of [
  ["800 MB", "success"], ["1GB", "success"], ["1.2 GB", "success"], ["1.3 GB", "warning"],
  ["2.4GB", "warning"], ["2.5GB", "danger"], ["1TB", "danger"], ["1KB", "success"],
]) assert.equal(color(size), expected, size)
for (const vram of [0, 1, 2, 8]) {
  let previous = -1
  for (let n = 1; n <= 160; n++) {
    const severity = ["success", "warning", "danger"].indexOf(color(n / 10 + "GB", vram * 1024))
    assert.ok(severity >= previous && severity >= 0)
    previous = severity
  }
}
assert.equal(modelColor("1GB"), undefined)
assert.equal(modelColor("1GB", { ramMib: 0, vramMib: 0 }), undefined)
const data = [
  { name: "qwen3", children: ["qwen3:0.6b", "qwen3:4b", "qwen3:14b"].map(name => ({ name, size: "1 GB" })) },
  { name: "llama3", children: [] },
]
const search = filterModels(data, " 4B ")
assert.deepEqual([...search.expanded], ["qwen3"])
assert.deepEqual(search.groups[0].children.map(item => item.name), ["qwen3:4b", "qwen3:14b"])
assert.equal(filterModels(data, "QWEN").groups[0].children.length, 3)
assert.equal(filterModels(data, " ").expanded.size, 0)
assert.equal(filterModels(data, "missing").groups.length, 0)
