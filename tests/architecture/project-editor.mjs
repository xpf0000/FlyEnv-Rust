import assert from "node:assert/strict"
import { registerHooks } from "node:module"
registerHooks({ resolve(specifier, context, next) {
  return next(["./ProjectPorts", "./ProjectPaths"].includes(specifier) ? specifier + ".ts" : specifier, context)
} })
const { portInputs, prepareProject, startFile } = await import("../../src/components/LanguageProjects/ProjectDraft.ts")

const base = {
  id: "test", isService: true, path: " /project ", comment: "  ", commandType: "command",
  runCommand: "  ./server start  ", runFile: "", envVar: "  A=1\nB=2 ", envFile: " keep.env ",
  projectPort: 3000, additionalProjectPorts: [4000], configPath: [{ name: " config ", path: " file ", selection: "picker" }],
  logPath: [], pidPath: "",
}
const snapshot = structuredClone(base)
const valid = prepareProject(base, " 0001 ", ["65535", " 230 "]).item
assert.equal(valid.path, "/project")
assert.equal(valid.comment, "")
assert.equal(valid.projectPort, 1)
assert.deepEqual(valid.additionalProjectPorts, [65535, 230])
assert.deepEqual(valid.configPath[0], { name: "config", path: "file", selection: "picker" })
assert.equal(valid.envVar, "A=1\nB=2")
for (const extras of [["3000"], ["1","01"], ["1e2"], [""], ["0"], ["65536"], null]) {
  const invalid = prepareProject(base, "3000", extras)
  assert.equal(invalid.item, undefined)
  assert.equal(invalid.errors.additional, true)
}
const invalid = prepareProject({ ...base, path: "", commandType: "file" }, "0", ["1"])
assert.deepEqual(invalid.errors, { path: true, launch: true, primary: true, additional: false })
const plain = prepareProject({ ...base, isService: false, runCommand: "" }, "not a port", null).item
assert.equal(plain.projectPort, 3000)
assert.deepEqual(plain.additionalProjectPorts, [4000])
assert.equal(plain.envFile, "keep.env")
assert.deepEqual(startFile(base, "/x/y", true), { runFile: "/x/y", path: "/x" })
assert.deepEqual(startFile({runCommand: ""}, "/x/y", true), { runFile: "/x/y", path: "/x", runCommand: "./y" })
assert.deepEqual(startFile({runCommand: ""}, "/x/y", false), { runFile: "/x/y", runCommand: "./y" })
assert.deepEqual(portInputs({...base, projectPort: 0}, { primary: '"3000"', additional: null }),
  {primary: '"3000"', additional: null, warning: true})
assert.equal(prepareProject(base, '"3000"', []).item, undefined)
assert.deepEqual(startFile({runCommand: ""}, "C:\\work\\start.bat", true),
  { runFile: "C:\\work\\start.bat", path: "C:\\work", runCommand: "./start.bat" })
assert.equal(startFile(base, "D:\\run.cmd", true).path, "D:\\")
assert.equal(startFile(base, "/tmp/has\\slash", true).path, "/tmp")
assert.deepEqual(base, snapshot)
for (const legacy of [null, ["3444", "3445"], ['"unknown"']]) {
  const preset = prepareProject(base, "3200", legacy, true)
  assert.equal(preset.item.projectPort, 3200)
  assert.deepEqual(preset.item.additionalProjectPorts, base.additionalProjectPorts)
  assert.equal(prepareProject(base, "0", legacy, true).errors.primary, true)
}
console.log("PASS project editor validation, hidden settings, file selection and malformed saved values")
