// Run node --test tests/architecture/kafka.cjs from the repository root.
// Real controllers and dictionaries. Isolated NSH signals, bridge calls and transfer clock.
const { test, beforeEach } = require("node:test")
const { createRequire } = require("node:module")
const { resolve } = require("node:path")
let locale = "en",
  tick
const backend = (code, message = "") => Object.assign(new Error(message), { code })
const ts = createRequire(resolve("../FlyEnv/package.json"))("typescript"),
  fs = require("node:fs"),
  assert = require("node:assert/strict")
const errors = [],
  messages = [],
  pause = () => new Promise((r) => setImmediate(r)),
  dependencies = {
    nsh: {
      signal(initial) {
        let v = initial
        return Object.assign(() => v, { set: (x) => (v = x), update: (fn) => (v = fn(v)) })
      },
    },
    "../../../lang": { locale: () => locale, registerMessages: () => {}, t: (k) => k },
    "../../../core/Notification": { fail: (e) => errors.push(String(e)), notify: (k) => messages.push(k) },
  }
function load(p) {
  const out = ts.transpileModule(fs.readFileSync("src/" + p + ".ts", "utf8"), {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
  }).outputText
  const exports = {}
  Function(
    "setTimeout",
    "clearTimeout",
    "exports",
    "require",
    out,
  )(
    (fn) => (tick = fn),
    () => (tick = undefined),
    exports,
    (k) => {
      if (!(k in dependencies)) throw Error(k)
      return dependencies[k]
    },
  )
  return exports
}
const pluginPath = "plugins/Kafka/",
  renderPath = pluginPath + "render/"
for (const lang of ["en", "zh"]) dependencies["./" + lang] = load(pluginPath + "lang/" + lang)
dependencies["../lang"] = load(pluginPath + "lang/index")
for (const s of ["lang", "compare-versions", "policy"]) dependencies["./" + s] = load(renderPath + s)

beforeEach(() => {
  locale = "en"
  errors.length = messages.length = 0
})
const { createTopics } = load(renderPath + "TopicController")
test("Java 17+ selection, ordered writes, failures and disposal", async () => {
  const policy = dependencies["./policy"]
  assert.equal(policy.javaMajorFromVersion("1.8.0_111"), 8)
  assert.equal(policy.javaMajorFromVersion("17.0.5_2"), 17)
  assert.equal(policy.kafkaJavaCandidateMajor({ num: 2100 }), 21)
  const { createKafkaStore } = load(renderPath + "store")
  let reads = 0,
    writes = 0,
    live = true,
    locked = false
  const store = createKafkaStore(
    {
      async specific(action, args) {
        if (action === "javaBindings") {
          reads++
          return {
            candidates: [
              { home: "a", major: 17, version: "17.1" },
              { home: "b", major: 21, version: "21" },
              { home: "c", major: 8, version: "1.8.1" },
            ],
            bindings: { "A//B/": { javaHome: "a", javaMajor: 17 } },
          }
        }
        assert.equal(action, "setJavaBinding")
        if (++writes === 1) throw Error("first")
        return { javaHome: args.javaHome, javaMajor: 21 }
      },
    },
    () => live,
    () => locked,
  )

  await Promise.all([store.refresh(), store.refresh()])
  assert.deepEqual(
    store.candidates().map((e) => e.path),
    ["b", "a"],
  )
  assert.equal(store.getBinding("A/B").javaHome, "a")
  assert.equal(reads, 1)
  await store.setBinding("A/B", "b")
  assert.equal(store.getBinding("A/B").javaHome, "a")
  await Promise.all([store.setBinding("A/B", "b"), store.setBinding("A/B", "a")])
  assert.equal(store.getBinding("A/B").javaHome, "b")
  locked = true
  await store.setBinding("A/B", "a")
  assert.equal(writes, 2)
  live = false
  await store.refresh()
  assert.equal(reads, 1)
  assert.deepEqual(errors, ["Error: first"])
})
test("Ignore late topic replies, validate before dispatch and never retry a committed change", async () => {
  let live = true
  let finish,
    count = 0,
    after = false
  const model = createTopics(
    {
      async specific(action, args) {
        if (action === "fetchTopics") {
          if (args.bin === "A") return new Promise((r) => (finish = r))
          if (after) throw Error("failed refresh")
          return count ? ["name", "z"] : ["z"]
        }
        if (action === "createTopic") {
          assert.equal(args.name, "name")
          count++
          return true
        }
        assert.equal(action, "deleteTopic")
        after = true
        return true
      },
    },
    () => live,
  )
  model.select({ bin: "A", javaHome: "a" })
  await pause()
  model.select({ bin: "B", javaHome: "b" })
  await pause()
  finish(["stale"])
  await pause()
  assert.deepEqual(model.names(), ["z"])
  model.creating.set(true)
  for (const [name, n] of [
    ["", 1],
    ["a b", 1],
    ["a".repeat(201), 1],
    ["a", 0],
    ["a", 101],
    ["a", 1.2],
  ]) {
    model.create(name, n)
    assert.ok(model.error())
  }
  await Promise.all([model.create(" name ", 100), model.create("other", 2)])
  assert.equal(count, 1)
  assert.deepEqual(model.names(), ["name", "z"])
  model.deleting.set("name")
  await model.remove()
  assert.deepEqual(model.names(), ["z"])
  assert.deepEqual(errors, ["Error: failed refresh"])
  assert.deepEqual(messages, ["success", "success"])
  assert.equal(model.busy(), false)
})
test("Preserve error codes and translate only recognized Kafka failures", () => {
  const { kafkaError } = dependencies["./lang"]
  locale = "zh-CN"
  for (const [code, param, pattern] of [
    ["javaBindRequired", "", "绑定 Java 17+"],
    ["javaMajorUnsupported", "11", "当前绑定：Java 11"],
    ["javaVersionTooOld", "11.0.3", "当前选择的是 Java 11.0.3"],
    ["javaBinNotFound", "/tool/bin/java", "未找到 Java 可执行文件：/tool/bin/java"],
    ["javaRuntimeRequired", "", "有效的 Java"],
    ["brokerUnavailable", "localhost:19092", "服务（localhost:19092）"],
    ["kraftUuidEmpty", "", "集群 uuid 为空"],
    ["kraftUuidFailed", "failed", "执行失败：failed"],
    ["kraftFormatFailed", "failed", "执行失败：failed"],
    ["topicTimeout", "", "超时"],
  ]) {
    const failure = kafkaError(backend(code, param))
    assert.equal(failure.code, code)
    assert.ok(failure.message.includes(pattern), failure.message)
  }
  const unexpected = backend("native_error", "error")
  assert.equal(kafkaError(unexpected), unexpected)
})
for (const action of ["createTopic", "deleteTopic"])
  test(action + " timeout permits reads only until broker status is known", async () => {
    let offline = false
    const calls = []
    const topic = createTopics(
      {
        async specific(method) {
          calls.push(method)
          if (method === action) {
            offline = true
            throw backend("topicTimeout")
          }
          assert.equal(method, "fetchTopics")
          if (offline) throw backend("brokerUnavailable", "localhost:9092")
          return ["old"]
        },
      },
      () => true,
    )
    const leave = topic.select({ bin: "A", javaHome: "one" })
    await pause()
    if (action === "createTopic") {
      topic.creating.set(true)
      await topic.create("new", 2)
    } else {
      topic.deleting.set("old")
      await topic.remove()
    }
    assert.deepEqual(calls, ["fetchTopics", action, "fetchTopics"])
    assert.equal(topic.operation(), undefined)
    assert.equal(topic.creating(), false)
    assert.equal(topic.deleting(), "")
    assert.equal(topic.unconfirmed(), true)
    assert.match(errors[0], /timed out/)
    assert.match(errors[1], /localhost:9092/)
    assert.deepEqual(messages, [])
    topic.creating.set(true)
    await topic.create("new", 2)
    topic.deleting.set("old")
    await topic.remove()
    assert.equal(calls.length, 3)
    leave()
    topic.select({ bin: "A", javaHome: "two" })
    await pause()
    assert.equal(topic.unconfirmed(), true)
    offline = false
    await topic.refresh()
    assert.equal(topic.unconfirmed(), false)
    assert.deepEqual(calls, ["fetchTopics", action, "fetchTopics", "fetchTopics", "fetchTopics"])
  })
test("Remounting on another Java binding waits for an outstanding mutation before checking its result", async () => {
  const calls = []
  let timeout
  const model = createTopics(
    {
      specific(method, { javaHome }) {
        calls.push([method, javaHome])
        if (method === "createTopic")
          return new Promise((_, reject) => (timeout = () => reject(backend("topicTimeout"))))
        return javaHome === "new" ? ["published"] : []
      },
    },
    () => true,
  )
  const leave = model.select({ bin: "k", javaHome: "old" })
  await pause()
  model.creating.set(true)
  const request = model.create("published", 1)
  await pause()
  leave()
  model.select({ bin: "k", javaHome: "new" })
  await pause()
  assert.equal(calls.length, 2)
  timeout()
  await request
  await pause()
  assert.deepEqual(calls, [
    ["fetchTopics", "old"],
    ["createTopic", "old"],
    ["fetchTopics", "new"],
  ])
  assert.deepEqual(model.names(), ["published"])
  assert.equal(model.unconfirmed(), false)
  assert.deepEqual(messages, [])
  assert.deepEqual(errors, [])
})
const staticModule = (dependencies["../core/Module/ModuleStaticItem"] = load("core/Module/ModuleStaticItem"))
dependencies["../core/Notification"] = dependencies["../../../core/Notification"]
const items = [{ version: "1" }, { version: "2" }],
  starts = []
const operations = {
  catalog: async () => items,
  download: async ({ version }) => {
    starts.push(version)
    return { version, state: "downloading" }
  },
  fail: dependencies["../core/Notification"].fail,
}
dependencies["../components/VersionManager/ManagedArchiveSource"] = {
  managedArchiveSource: () => ({ operations, source: new staticModule.StaticController(operations) }),
}
const lib = (dependencies["../ParallelArchiveSource"] = load("plugins/ParallelArchiveSource"))
dependencies["./config"] = { ntpModuleId: "ntp-server" }
const { ntpVersions } = load("plugins/NtpServer/Versions")
test("Kafka and NTP cancel independent versions and reject stale polls after retry and disposal", async () => {
  for (const label of ["NTP Server ", "Kafka-"]) {
    let release,
      events = [],
      wait = () => tick()
    const client = {
      async specific(action, args) {
        if (action === "cancelTransfer") {
          events.push(args.version)
          return { ...args, state: "cancelled" }
        }
        assert.equal(action, "transfers")
        events.push(action)
        return new Promise((r) => (release = r))
      },
    }
    const { source } =
      label === "Kafka-"
        ? lib.parallelArchiveSource(client, {}, { module: "kafka", label: "Kafka", name: (v) => label + v })
        : ntpVersions(client, {})
    await source.refresh()
    assert.deepEqual(
      source.catalog().map((e) => e.name),
      ["1", "2"].map((v) => label + v),
    )
    await Promise.all([source.download(items[0]), source.download(items[1]), source.download(items[0])])
    void wait()
    await source.forRow(items[0]).cancel()
    assert.deepEqual(events, ["transfers", "1"])
    assert.equal(source.forRow(items[0]).active(), false)
    assert.equal(source.forRow(items[1]).active(), true)
    await source.download(items[0])
    release([
      { version: "1", state: "cancelled" },
      { version: "2", state: "verifying" },
    ])
    await pause()
    assert.equal(source.forRow(items[0]).transfer().state, "downloading")
    assert.equal(source.forRow(items[1]).transfer().state, "verifying")
    void wait()
    source.dispose()
    release([{ version: "1", state: "error", error: "late" }])
    await pause()
    assert.equal(source.forRow(items[0]).transfer().state, "downloading")
  }
  assert.deepEqual(starts, ["1", "2", "1", "1", "2", "1"])
  assert.deepEqual(errors, [])
})

test("A preflight failure keeps the create dialog open and does not replay or lock it", async () => {
  locale = "zh"
  const calls = []
  const model = createTopics(
    {
      async specific(method) {
        calls.push(method)
        if (method === "createTopic") throw backend("brokerUnavailable", "localhost:9092")
        return []
      },
    },
    () => true,
  )
  model.select({ bin: "k", javaHome: "java" })
  await pause()
  model.creating.set(true)
  await model.create("demo", 2)
  assert.equal(model.creating(), true)
  assert.equal(model.unconfirmed(), false)
  assert.equal(model.operation(), undefined)
  assert.match(model.error(), /无法连接到 Kafka 服务（localhost:9092）/)
  assert.deepEqual(calls, ["fetchTopics", "createTopic"])
})
