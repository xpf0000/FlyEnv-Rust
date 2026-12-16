// Run with the pinned checkout's tsx binary and a local macOS plugin worker.
// All original and native writes are restricted to this synthetic workspace.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {randomUUID} from 'node:crypto'
import {mkdir, mkdtemp, readFile, readdir, realpath, rename, rm, stat, writeFile} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {pathToFileURL} from 'node:url'

const [reference, worker] = await Promise.all(process.argv.slice(2).map(file => realpath(file)))
const pinned = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
execFileSync('git', ['-C', reference, 'diff', '--exit-code', '--quiet', pinned, '--', 'plugins/ai-memory'])
const path = join(reference, 'plugins/ai-memory/fork/MemoryWorkspace.ts')
const {MemoryWorkspace} = await import(pathToFileURL(path).href)
const {draft, update} = JSON.parse(await readFile(
  new URL('../../../crates/plugin-worker/src/memory/record/original.json', import.meta.url), 'utf8'
))
const base = await realpath(await mkdtemp(join(tmpdir(), 'flyenv-maintenance-parity-')))
const root = join(base, 'memory')
const lock = join(root, '.flyenv-owner.lock')
const project = join(base, 'project')
const get = {scope: 'global', id: update.id}
const requests = async operations => {
  const descriptor = {dataRoot: root, pluginId: 'ai-memory', moduleId: 'ai-memory',
    installGeneration: 'fixture', workerGeneration: randomUUID()}
  const list = [['initialize', descriptor], ...operations, ['close', []]]
  const input = list.map(([method, args], id) => JSON.stringify({id, method, args})).join('\n') + '\n'
  const output = execFileSync(worker, [], {input, timeout: 30000, cwd: base,
    encoding: 'utf8', env: {HOME: base, CFFIXED_USER_HOME: base, TMPDIR: base}})
  const replies = output.trim().split('\n').map(row => JSON.parse(row)).sort((a, b) => a.id - b.id)
  assert.equal(replies.length, list.length)
  replies.forEach(({id, error}, index) => {
    assert.equal(id, index)
    assert.equal(error, undefined)
  })
  assert.equal(replies[0].result, true)
  assert.equal(replies.at(-1).result, true)
  return replies.slice(1, -1).map(r => r.result)
}

const success = result => {
  assert.equal(result.outcome, 'success', JSON.stringify(result))
  return result.data
}
const original = async work => {
  const workspace = await MemoryWorkspace.open(root)
  try {
    await work(workspace, async (method, input) => success(await workspace.run(engine => engine.call(method, input))))
  } finally {
    await workspace.close()
  }
}

try {
  await mkdir(root)
  await mkdir(join(root, 'empty'))
  await mkdir(project)
  await writeFile(lock, 'lock fixture')
  const inode = (await stat(lock)).ino
  let scoped, forgotten
  const source = join(base, 'renamed-original')
  await original(async (workspace, call) => {
    await call('store', draft)
    await call('update', update)
    scoped = await call('store', {...draft, scope: 'project', project_path: project})
    const saved = await call('store', {...draft, request_id: randomUUID()})
    forgotten = {scope: 'global', id: saved.id, request_id: randomUUID(), expected_revision: 1}
    await call('forget', forgotten)
    const backup = success(await workspace.backup(base))
    await rename(backup.path, source)
  })
  const backupId = randomUUID(), restoreId = randomUUID()
  const newer = {...update, changes: {content: 'third version'}, request_id: randomUUID(), expected_revision: 2}
  const [edited, backup, duplicate, receipt, restored, current, first, scopedRead, deletion] = await requests([
    ['update', [newer]], ['backup', [base, backupId]], ['backup', [base, backupId]],
    ['maintenanceResult', [backupId]], ['restoreBackup', [source, restoreId]], ['get', [get]],
    ['get', [{...get, revision: 1}]], ['get', [{scope: 'project', project_path: project, id: scoped.id}]],
    ['forget', [forgotten]]
  ])
  assert.equal(success(edited).revision, 3)
  assert.deepEqual(backup, duplicate)
  assert.deepEqual(backup, receipt)
  const native = success(backup).path
  const safety = success(restored).safetyBackupPath
  assert.equal(success(current).revision, 2)
  assert.equal(success(first).content, draft.content)
  assert.equal(success(scopedRead).content, draft.content)
  assert.equal(success(deletion).cleanup_state, 'complete')
  assert.equal((await stat(lock)).ino, inode)
  assert.equal((await readdir(base)).filter(name => name.startsWith('AI-Memory-')).length, 2)
  console.log('PASS original snapshot restored by Rust with ordered writes, receipt replay and intact lock')
  for (const path of [native, safety]) {
    assert.deepEqual(await readdir(join(path, 'data', 'empty')), [])
    assert(!(await readdir(join(path, 'data'))).includes('.flyenv-owner.lock'))
    await original(async (ws, call) => {
      success(await ws.restore(path))
      assert.equal((await call('get', get)).content, newer.changes.content)
      assert.equal((await call('get', {...get, revision: 1})).content, draft.content)
      assert.equal((await call('update', newer)).revision, 3)
      assert.equal((await call('forget', forgotten)).cleanup_state, 'complete')
      assert.equal((await call('get', {scope: 'project', project_path: project, id: scoped.id})).content, draft.content)
    })
  }
  assert.equal((await stat(lock)).ino, inode)
  console.log('PASS original restored Rust snapshot and safety copy with history, project map and tombstone')
} finally {
  await rm(base, {recursive: true})
}
