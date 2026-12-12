import assert from "node:assert/strict"
import { registerHooks } from "node:module"
const fake = "export const signal=v=>{const f=()=>v;f.set=x=>{v=x};return f}"
registerHooks({
  resolve(id, context, next) {
    if (id === "nsh") return { url: "data:text/javascript," + encodeURIComponent(fake), shortCircuit: true }
    if (id.endsWith("/DocumentController")) return next(id + ".ts", context)
    return next(id, context)
  },
})
const { ProjectDocuments } = await import("../../src/components/LanguageProjects/ProjectDocuments.ts")
const doc = (key) => ({ key, name: key, path: "/private/" + key })
const groups = (k) => ({ configs: [doc(k + "-a"), doc(k + "-b")], environment: [doc(k + "-env")], logs: [doc(k + "-out")] })
let finish,
  accepted = false,
  saved = []
const files = new ProjectDocuments(
  {
    list: (id) => (id === "late" ? new Promise((r) => (finish = r)) : Promise.resolve(groups(id))),
    read: async (k) => ({ path: "/private/" + k, text: k, revision: k + "-revision" }),
    save: async (text, revision) => {
      saved.push([text, revision])
      return { path: "/private/b-a", text, revision: "next" }
    },
    discard: async () => accepted,
    saved() {},
  },
  () => true,
)
const late = files.open("late", "configs")
await files.close()
await files.open("b", "configs")
finish(groups("late"))
await late
assert.equal(files.selected().key, "b-a")
await files.document().load()
files.document().replaceDraft("edited")
await files.select("b-b")
await files.close()
assert.equal(files.selected().key, "b-a")
assert.equal(files.document().draft(), "edited")
await files.document().save()
assert.deepEqual(saved, [["edited", "b-a-revision"]])
await files.select("b-b")
await files.document().load()
files.document().replaceDraft("discarded")
accepted = true
await files.open("other", "logs")
assert.equal(files.selected().key, "other-out")
assert.equal(files.document(), null)
await files.close()
assert.equal(files.active(), null)
assert.equal(files.fileError(), "")
console.log("PASS project document target, late read, guarded change and revision-bound save")
await files.open("a", "environment")
await files.document().load()
assert.equal(files.selected().key, "a-env")
files.document().replaceDraft("# edited")
await files.document().save()
assert.deepEqual(saved.at(-1), ["# edited", "a-env-revision"])
await files.close()
console.log("PASS separate .flyenv revision and draft")
