// Run from FlyEnv-Rust with the reference repo's tsx binary. Pass the
// reference root and a locally built flyenv-plugin-worker as arguments.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {readFile, readdir, realpath, mkdtemp, rm} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {pathToFileURL} from 'node:url'

const [reference, worker] = await Promise.all(process.argv.slice(2).map(file => realpath(file)))
const pinned = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
execFileSync('git', ['-C', reference, 'diff', '--exit-code', '--quiet', pinned, '--', 'plugins/ai-memory'])
const source = name => import(pathToFileURL(join(reference, 'plugins/ai-memory', name + '.ts')).href)
const {RecordStore} = await source('fork/RecordStore')
const {ScopeCoordinator} = await source('fork/ScopeCoordinator')
const {Deletion} = await source('fork/Deletion')
const {PREVIEW_BUDGETS} = await source('core/limits')
const {draft, update} = JSON.parse(await readFile(
  new URL('../../../crates/plugin-worker/src/memory/record/original.json', import.meta.url), 'utf8'
))
const {id} = update
const edited = {
  ...update, request_id: '3d5d2144-b6f9-4975-a272-fb469c56841f', expected_revision: 2,
  reason: 'Body correction', changes: {content: 'new body'}
}
const forget = {
  scope: 'global', id, expected_revision: 3, request_id: '7eaefb29-f4d0-487f-85f5-c3ade8c6fa61'
}
const get = {scope: 'global', id}
const observe = (result, revision) => {
  assert.equal(result.outcome, 'success')
  assert.equal(result.data.revision, revision)
  assert.equal(result.data.id, id)
}

async function verify(root, interrupted) {
  const directory = join(root, 'global')
  const run = work => new ScopeCoordinator().run({key: 'global', directory}, work)
  const store = new RecordStore(PREVIEW_BUDGETS)
  const native = operations => {
    const descriptor = {
      dataRoot: root, pluginId: 'ai-memory', moduleId: 'ai-memory',
      installGeneration: 'reference', workerGeneration: 'isolated'
    }
    const requests = [['initialize', descriptor], ...operations.map(([k, arg]) => [k, [arg]]), ['close', []]]
    const input = requests.map(([method, args], id) => JSON.stringify({id, method, args})).join('\n') + '\n'
    const response = execFileSync(worker, [], {
      input, encoding: 'utf8', timeout: 15000, cwd: root,
      env: {HOME: root, CFFIXED_USER_HOME: root, TMPDIR: root}
    }).trim().split('\n').map(line => JSON.parse(line))
    assert.equal(response.length, requests.length)
    response.forEach((entry, id) => {
      assert.equal(entry.id, id)
      assert.equal(entry.error, undefined)
    })
    assert.equal(response[0].result, true)
    assert.equal(response.at(-1).result, true)
    return response.slice(1, -1).map(r => r.result)
  }

  await run(async lease => {
    observe(await store.store(lease, draft), 1)
    observe(await store.update(lease, update), 2)
  })
  const results = native([['store', draft], ['update', update], ['update', edited], ['get', get]])
  results.forEach((item, i) => observe(item, [1, 2, 3, 3][i]))
  assert.equal(results[3].data.content, edited.changes.content)
  await run(async lease => {
    observe(await store.store(lease, draft), 1)
    observe(await store.update(lease, update), 2)
    observe(await store.update(lease, edited), 3)
    assert.equal((await store.get(lease, get)).data.content, edited.changes.content)
    assert.equal((await store.get(lease, {...get, revision: 1})).data.content, draft.content)
    if (interrupted) {
      const deletion = new Deletion(store, {unlink: async () => {throw new Error('fixture')}})
      assert.equal((await deletion.forget(lease, forget)).outcome, 'partial')
    }
  })
  const bodies = join(directory, 'bodies', id)
  assert.equal((await readdir(bodies)).length, 2)
  if (interrupted) {
    assert.equal(native([['get', get]])[0].outcome, 'deleted')
    assert.deepEqual(await readdir(bodies), [])
  }
  const [receipt, historical] = native([['forget', forget], ['get', {...get, revision: 1}]])
  observe(receipt, 4)
  assert.equal(receipt.data.cleanup_state, 'complete')
  assert.equal(historical.outcome, 'deleted')
  assert.deepEqual(await readdir(bodies), [])
  await run(async lease => {
    const replay = await new Deletion(store).forget(lease, forget)
    observe(replay, 4)
    assert.equal(replay.data.cleanup_state, 'complete')
    assert.equal((await store.get(lease, {...get, revision: 1})).outcome, 'deleted')
  })
}

for (const interrupted of [false, true]) {
  const root = await realpath(await mkdtemp(join(tmpdir(), 'flyenv-record-parity-')))
  try {
    await verify(root, interrupted)
    console.log('PASS receipt replay and ' + (interrupted ? 'recovery of original pending deletion' : 'native deletion'))
  } finally {
    await rm(root, {recursive: true})
  }
}
