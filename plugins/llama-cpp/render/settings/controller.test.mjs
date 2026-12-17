// Run in Node 24 with --experimental-transform-types. The NSH signals and
// dialogs, native request transport and visual notices are replaced.
import assert from "node:assert/strict"
import { registerHooks } from "node:module"
import { test } from "node:test"

const replaced = {
  nsh: "export function signal(value) { const read = () => value; read.set = next => { value = next }; return read }",
  "nsh/base": "export const AlertDialog = { show: input => globalThis.answer(input) }",
  "flyenv-native": "export const FlyEnv = { request: (...args) => globalThis.native(...args) }",
  "../../../../src/core/Notification": "export function notify() {}",
  "../../../../src/components/UI": "export async function confirm() { return true }",
}

registerHooks({ resolve(name, context, next) {
  if (Object.hasOwn(replaced, name)) {
    return { shortCircuit: true, url: "data:text/javascript," + encodeURIComponent(replaced[name]) }
  }
  if (!name.startsWith(".") || /\.[cm]?[jt]sx?$/.test(name)) return next(name, context)
  try { return next(name + ".ts", context) }
  catch (error) {
    if (error.code !== "ERR_MODULE_NOT_FOUND") throw error
    return next(name + "/index.ts", context)
  }
} })

const { settingsController } = await import("./Controller.ts")
const { modelFileKey } = await import("../../shared/modelFile.ts")
const runtime = { bin: "/isolated/llama-server", version: "b1", components: { backend: "metal" } }
const models = ["first", "second"].map(name => ({
  repoId: "fixture/models", revision: "main", path: name + ".gguf",
  localPath: "/isolated/" + name + ".gguf", size: 20, standalone: true,
}))
const [first, second] = models.map(modelFileKey)

function fixture(overrides = {}) {
  let profile = {
    schemaVersion: 2, revision: 2, selectedModelKey: first, initialBase: {},
    service: { host: "127.0.0.1", port: 8080, revision: 1 },
    modelProfiles: Object.fromEntries(models.map(model => [
      modelFileKey(model), {
        modelKey: modelFileKey(model), revision: 2, base: {}, multimodal: { mode: "unset" },
        performance: {}, chat: { template: { kind: "model" } }, speculation: { mode: "default" },
        sampling: {}, extraArgsText: "", backendOverrides: {}, fingerprint: { size: 20 },
      },
    ])),
  }
  let choice = "continue", saveError = false, previewError = false, launchError = false
  let applied = 0, selectWhileSaving = false
  const calls = []
  globalThis.answer = async input => {
    assert.deepEqual(input.actions.map(action => action.id), ["save", "discard", "continue"])
    return { action: choice }
  }
  globalThis.native = async (route, body) => {
    const name = route.replace(/^llama-cpp\.ext\./, "")
    const args = JSON.parse(body)
    calls.push([name, args])
    switch (name) {
      case "modelRoot": return JSON.stringify("/isolated/default-models")
      case "loadSettings": case "ensureProfile": return JSON.stringify(profile)
      case "applyLegacyImport": {
        assert.deepEqual(args, { token: "approved" })
        profile = { ...profile, revision: profile.revision + 1,
          service: { ...profile.service, port: 9086 }, selectedModelKey: second }
        return JSON.stringify({ models: 1, profiles: 1, runtimes: 1, warnings: [], selectedRuntime: runtime.bin })
      }
      case "prepareLaunch": return JSON.stringify(previewError
        ? { issues: [{ message: "incompatible model" }] } : { prepared: {}, issues: [] })
      case "saveService": {
        assert.equal(args.expected, profile.service.revision)
        if (saveError) throw new Error("write denied")
        profile = { ...profile, revision: profile.revision + 1,
          selectedModelKey: selectWhileSaving ? second : profile.selectedModelKey,
          service: { ...args.value, revision: profile.revision + 1 } }
        return JSON.stringify(profile)
      }
      case "saveProfile": {
        assert.equal(args.expected, profile.modelProfiles[args.value.modelKey].revision)
        if (saveError) throw new Error("write denied")
        profile = { ...profile, revision: profile.revision + 1,
          modelProfiles: { ...profile.modelProfiles, [args.value.modelKey]: { ...args.value, revision: profile.revision + 1 } } }
        return JSON.stringify(profile)
      }
      case "applyLaunch": {
        assert.equal(args.expectedServiceRevision, profile.service.revision)
        if (args.expectedSelectedModelKey !== profile.selectedModelKey) throw new Error("stale launch selection")
        assert.equal(args.expectedProfileRevision, profile.modelProfiles[profile.selectedModelKey].revision)
        if (launchError) throw new Error("server failed to start")
        return JSON.stringify({ status: { state: "running" } })
      }
      default: throw new Error("Unexpected operation " + name)
    }
  }
  const state = settingsController({
    models: () => models, runtimes: () => [runtime], currentRuntime: () => runtime, running: () => false,
    refreshModels: async () => {}, onApplied: async () => { applied++ }, openRepository: () => {},
    ...overrides,
  })
  return { state, calls, applied: () => applied, choose: value => { choice = value },
    setSaveError: value => { saveError = value }, setPreviewError: value => { previewError = value },
    setLaunchError: value => { launchError = value },
    selectDifferentModelWhileSaving: () => { selectWhileSaving = true } }
}

test("service draft leave choices keep failed saves visible and discard exactly once", async () => {
  const { state, calls, choose, setSaveError } = fixture()
  await state.initialize()
  assert.equal(state.defaultRoot(), "/isolated/default-models")
  state.service.change(value => { value.port = 8090 })
  assert.equal(await state.canLeave(), false)
  assert.equal(state.service.value().port, 8090)
  choose("save")
  setSaveError(true)
  assert.equal(await state.canLeave(), false)
  assert.match(state.error(), /write denied/)
  assert.equal(state.dirty(), true)
  choose("discard")
  assert.equal(await state.canLeave(), true)
  assert.equal(state.service.value().port, 8080)
  assert.equal(await state.canLeave(), true)
  assert.deepEqual(calls.filter(([name]) => name === "saveService").map(([, args]) => args.expected), [1])
})

test("editing a different model saves its own revision without changing the service model", async () => {
  const { state, calls } = fixture()
  await state.initialize()
  assert.equal(await state.openModel(second), true)
  assert.equal(state.selected(), false)
  state.profile.change(value => { value.base.contextSize = 0 })
  assert.equal(await state.save(), true)
  assert.equal(state.snapshot().selectedModelKey, first)
  assert.equal(state.snapshot().modelProfiles[second].base.contextSize, 0)
  await state.apply()
  assert.equal(calls.some(([name]) => name === "applyLaunch"), false)
})

test("preflight blocks before save, while a failed launch keeps the committed draft", async () => {
  const { state, calls, applied, setPreviewError, setLaunchError } = fixture()
  await state.initialize()
  state.service.change(value => { value.port = 8093 })
  setPreviewError(true)
  await state.apply()
  assert.match(state.error(), /incompatible model/)
  assert.equal(state.dirty(), true)
  assert.deepEqual(calls.slice(-1).map(([name]) => name), ["prepareLaunch"])
  setPreviewError(false)
  setLaunchError(true)
  await state.apply()
  assert.deepEqual(calls.slice(-3).map(([name]) => name), ["prepareLaunch", "saveService", "applyLaunch"])
  assert.equal(state.service.value().port, 8093)
  assert.equal(state.dirty(), false)
  assert.match(state.error(), /Settings saved.*server failed/)
  assert.equal(applied(), 1)
})

test("applying settings never substitutes a model selected after preflight", async () => {
  const { state, calls, selectDifferentModelWhileSaving } = fixture()
  await state.initialize()
  state.service.change(value => { value.port = 8094 })
  selectDifferentModelWhileSaving()
  await state.apply()
  assert.equal(calls.find(([name]) => name === "prepareLaunch")[1].modelKey, first)
  assert.equal(calls.find(([name]) => name === "applyLaunch")[1].expectedSelectedModelKey, first)
  assert.equal(state.snapshot().selectedModelKey, second)
  assert.equal(state.service.value().port, 8094)
  assert.match(state.error(), /Settings saved.*stale launch selection/)
})

test("legacy import protects dirty drafts and refreshes each committed result independently", async () => {
  const refreshed = []
  const { state, calls } = fixture({
    refreshImportedModels: async () => { refreshed.push("models"); throw new Error("catalogue unavailable") },
    refreshRuntimes: async bin => { refreshed.push(bin) },
  })
  await state.initialize()
  state.service.change(value => { value.port = 8090 })
  await assert.rejects(state.applyLegacyImport("approved"))
  assert.equal(state.service.value().port, 8090)
  assert.equal(calls.some(([name]) => name === "applyLegacyImport"), false)
  state.discard()
  const imported = await state.applyLegacyImport("approved")
  assert.equal(imported.result.selectedRuntime, runtime.bin)
  assert.match(imported.refreshErrors.join(), /catalogue unavailable/)
  assert.deepEqual(refreshed, ["models", runtime.bin])
  assert.equal(state.service.value().port, 9086)
  assert.equal(state.snapshot().selectedModelKey, second)
})
