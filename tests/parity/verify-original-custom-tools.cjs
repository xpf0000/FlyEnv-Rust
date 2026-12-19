// Execute the original tool store against a disposable app.tools.json.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const fs = require('node:fs/promises')
const { existsSync } = require('node:fs')
const { createRequire } = require('node:module')
const os = require('node:os')
const path = require('node:path')
const vm = require('node:vm')

const original = path.resolve(process.argv[2] ?? '../FlyEnv')
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
const file = 'src/render/components/Tools/store.ts'
const originalRequire = createRequire(path.join(original, 'package.json'))
const { transformSync } = originalRequire('esbuild')
const source = execFileSync('git', ['-C', original, 'show', `${pin}:${file}`], { encoding: 'utf8' })
const { code } = transformSync(source, { loader: 'ts', format: 'cjs', target: 'node22' })

async function verify() {
  const root = await fs.mkdtemp(path.join(os.tmpdir(), 'flyenv-legacy-tools-'))
  const settings = path.join(root, 'app.tools.json')
  const existingId = '11112222333344445555666677778888'
  const newId = 'aaaabbbbccccddddeeeeffff00001111'
  const stored = { like: [existingId, 'url-parse', 'UrlParse'], custom: [
    { id: existingId, label: '旧链接', component: 'https://example.test/reference', isCustom: true, type: 'Custom', index: 0 },
  ] }
  const launched = []
  let gate = Promise.resolve()
  let pendingWrite = Promise.resolve()
  const modules = {
    vue: originalRequire('vue'),
    '@/util/Index': { uuid: () => newId },
    '@/util/path-browserify': { join: path.join },
    '@/util/NodeFn': {
      fs: {
        existsSync,
        readFile: (file) => fs.readFile(file, 'utf8'),
        writeFile(file, content) {
          assert.equal(file, settings)
          pendingWrite = gate.then(() => fs.writeFile(file, content))
          return pendingWrite
        },
      },
      shell: { openExternal: (url) => launched.push(url) },
    },
  }
  const createStore = () => {
    const module = { exports: {} }
    const evaluate = vm.runInNewContext(`(function (require, module, exports) { ${code}\n})`, {
      window: { Server: { BaseDir: root } },
    })
    evaluate((name) => modules[name], module, module.exports)
    return module.exports.AppToolStore
  }
  const read = async () => JSON.parse(await fs.readFile(settings, 'utf8'))
  const load = async () => {
    const store = createStore()
    store.init()
    for (let attempt = 0; attempt < 40; attempt++) {
      if (store.custom.length || store.like.length) return store
      await new Promise(resolve => setTimeout(resolve, 10))
    }
    assert.fail('The original tool store did not load the fixture')
  }

  try {
    await fs.writeFile(settings, JSON.stringify(stored))
    const store = await load()
    assert.equal(store.custom[0].component, stored.custom[0].component)
    assert.deepEqual(Array.from(store.like), stored.like)

    let publish
    gate = new Promise(resolve => { publish = resolve })
    await store.doAdd({ label: 'Build notes', component: 'https://example.test/builds' })
    assert.equal(store.adding, false)
    assert.equal(store.custom[0].id, newId)
    assert.deepEqual(await read(), stored)
    publish()
    await pendingWrite

    store.doLike(store.custom[0])
    await pendingWrite
    store.doLike(store.custom[0])
    await pendingWrite
    assert.deepEqual((await read()).like, [...stored.like, newId])

    const restored = await load()
    await restored.doAdd({ id: newId, label: 'Updated notes', component: 'https://example.test/updated' })
    await pendingWrite
    assert.equal((await read()).custom[0].label, 'Updated notes')
    if (process.argv[3]) await fs.copyFile(settings, path.resolve(process.argv[3]), fs.constants.COPYFILE_EXCL)
    restored.openUrl(restored.custom[0].component)
    assert.deepEqual(launched, ['https://example.test/updated'])
    restored.doDel(restored.custom[0])
    await pendingWrite
    assert.deepEqual(await read(), { custom: stored.custom, like: stored.like })
    console.log('Original tool store restored legacy links, edited by ID and removed the favorite on deletion. Add returned before persistence.')
  } finally {
    await fs.rm(root, { recursive: true, force: true })
  }
}

verify().catch(error => { console.error(error); process.exitCode = 1 })
