import assert from "node:assert/strict"
import { execFileSync } from "node:child_process"
import {
  chmodSync,
  existsSync,
  mkdirSync,
  readFileSync,
  renameSync,
  statSync,
  symlinkSync,
  writeFileSync,
} from "node:fs"
import { dirname, join } from "node:path"
import { setTimeout as wait } from "node:timers/promises"
import etcd from "./src/fork/module/ETCD"
import envSync from "./src/shared/EnvSync"

const [root, bin, ctl, version, client, peer] = process.argv.slice(2)
const base = join(root, "managed files")
globalThis.Server = { BaseDir: base, AppDir: dirname(bin), Proxy: {} }
envSync.setProvider({
  get: async () => ({
    env: { HOME: root, TMPDIR: root, PATH: "/usr/bin:/bin" },
    revision: 1,
  }),
  invalidate: async () => 2,
})
etcd.init()
const conf = await etcd.initConfig()
const template = conf + ".default"
const text = readFileSync(conf, "utf8")
assert.equal(text, readFileSync(template, "utf8"))
const local = text
  .replaceAll("0.0.0.0", "127.0.0.1")
  .replaceAll(":2379", ":" + client)
  .replaceAll(":2380", ":" + peer)
writeFileSync(conf, local)
renameSync(template, template + ".saved")
await etcd.initConfig()
assert(!existsSync(template))
assert.equal(readFileSync(conf, "utf8"), local)
const alias = join(root, "alias")
const bad = join(root, "non-server")
mkdirSync(alias)
mkdirSync(bad)
symlinkSync(bin, join(alias, "etcd"))
const invalid = join(bad, "etcd")
writeFileSync(invalid, "#!/bin/sh\nprintf 'etcdctl version: 9.9.9\n'\n")
chmodSync(invalid, 0o700)
const scanned = await etcd.allInstalledVersions({
  etcd: { dirs: [dirname(bin), alias, bad] },
})
assert.equal(scanned.filter((row) => row.bin === bin).length, 1)
assert.equal(scanned.find((row) => row.bin === bin)?.version, version)
const badRow = scanned.find((row) => row.bin === invalid)
assert(badRow && !badRow.version && badRow.enable === true) // Pinned fork compares undefined !== null.

const selected = { bin, version, typeFlag: "etcd" }
assert.deepEqual(
  etcd.getConfigFiles().map((v) => v.path),
  [conf, template],
)
assert.deepEqual(etcd.getLogFiles(), [])
const logs = etcd.getLogFiles(selected)
const pidPath = join(dirname(conf), "etcd.pid")
const relativeData = "private store/dataset"
const relativeWal = "private store/write ahead"
const fakeDb = join(dirname(conf), "etcd-flyenv-test.etcd")
const command = (...args: string[]) =>
  execFileSync(
    ctl,
    [
      `--endpoints=http://127.0.0.1:${client}`,
      "--dial-timeout=1s",
      "--command-timeout=2s",
      ...args,
    ],
    { encoding: "utf8", timeout: 5000, stdio: ["ignore", "pipe", "pipe"] },
  ).trim()
const pids = []
for (let i = 0; i < 4; i++) {
  if (i === 2) {
    writeFileSync(
      conf,
      local +
        '\n# valid YAML with quoted paths and inline comments\ndata-dir: "' +
        relativeData +
        '" # private test database\nwal-dir: "' +
        relativeWal +
        '"\n',
    )
  }
  const expectedDb = join(
    dirname(bin),
    i < 2 ? "etcd-flyenv-test.etcd" : relativeData,
    "member/snap/db",
  )
  let pid = 0
  try {
    const started = await etcd._startServer(selected)
    pid = Number(started["APP-Service-Start-PID"])
    assert.equal(Number(readFileSync(pidPath, "utf8")), pid)
    const request = join(root, "observe-" + pid)
    writeFileSync(request + ".request", String(pid))
    for (
      let attempt = 0;
      attempt < 100 && !existsSync(request + ".ack");
      attempt++
    )
      await wait(50)
    assert(
      existsSync(request + ".ack"),
      "parent failed to observe both sockets",
    )
    const status = JSON.parse(command("endpoint", "status", "-w", "json"))[0]
      .Status
    assert(status.leader && status.version === version)
    const value = version + (i < 2 ? "-defaults" : "-explicit")
    if (i % 2 === 0) {
      assert.equal(command("get", "fixture", "--print-value-only"), "")
      assert.equal(command("put", "fixture", value), "OK")
    }
    assert.equal(command("get", "fixture", "--print-value-only"), value)
    if (i >= 2) assert(statSync(join(dirname(bin), relativeWal)).isDirectory())
    assert(statSync(expectedDb).isFile() && !existsSync(fakeDb))
    assert(
      readFileSync(logs[0].path, "utf8").includes(
        "ready to serve client requests",
      ),
    )
    pids.push(pid)
  } finally {
    if (pid) {
      process.kill(pid, "SIGTERM")
      for (let attempt = 0; attempt < 150; attempt++) {
        try {
          process.kill(pid, 0)
        } catch {
          break
        }
        await wait(50)
      }
      assert.throws(() => process.kill(pid, 0), { code: "ESRCH" })
    }
  }
}
assert.equal(new Set(pids).size, 4)
assert(readFileSync(logs[0].path, "utf8").includes("closed etcd server"))
console.log(
  JSON.stringify({
    version,
    pids,
    client,
    peer,
    db: "<copied installation>/etcd-flyenv-test.etcd/member/snap/db",
    relativeData,
    relativeWal,
    scanned: scanned.length,
    invalidEnabled: badRow.enable,
    logs: logs.map((log) => log.name),
  }),
)
