import assert from "node:assert/strict"
import {
  inspectPorts,
  projectPort,
  projectUrl,
} from "../../src/components/LanguageProjects/ProjectPorts.ts"

for (const value of ["", "0", "1e2", "-1", "0x12", "1.3", "65536"])
  assert.equal(projectPort(value), undefined)
assert.equal(projectPort(" 0001 "), 1)
assert.equal(projectPort("65535"), 65535)
const item = {
  projectPort: 3000,
  additionalProjectPorts: [4000, "5000", 0, 1.5, 4000, 3000, null, 65536, 5000],
}
assert.deepEqual(inspectPorts(item), { primary: 3000, extra: [4000, 5000], invalid: true })
assert.equal(projectUrl(item, 5000, true), "http://127.0.0.1:5000")
assert.equal(projectUrl(item, 3000, true), undefined)
item.additionalProjectPorts = [4000]
assert.equal(projectUrl(item, 5000, true), undefined)
item.projectPort = "3000"
assert.equal(projectUrl(item, 3000, false), undefined)
assert.deepEqual(inspectPorts(item), { primary: undefined, extra: [4000], invalid: true })
console.log("PASS numeric project port boundaries, invalid storage, deduplication and current membership")

assert.deepEqual(inspectPorts({ projectPort: 3000 }), { primary: 3000, extra: [], invalid: false })
for (const malformed of [null, "4000", 4000, {}])
  assert.deepEqual(inspectPorts({ projectPort: 3000, additionalProjectPorts: malformed }), {
    primary: 3000,
    extra: [],
    invalid: true,
  })
