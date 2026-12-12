// Exercise the pinned Code Library store with real IndexedDB in isolated Chromium.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const fs = require('node:fs/promises')
const { createRequire } = require('node:module')
const path = require('node:path')
const { app, BrowserWindow } = require('electron')

const original = path.resolve(process.env.FLYENV_ORIGINAL_REPO ?? '../FlyEnv')
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
const storePath = 'src/render/components/Tools/CodeLibrary/setup.ts'
const originalRequire = createRequire(path.join(original, 'package.json'))
const { build } = originalRequire('esbuild')
const store = execFileSync('git', ['-C', original, 'show', `${pin}:${storePath}`], { encoding: 'utf8' })

app.on('window-all-closed', () => {})

async function main() {
  const root = process.env.FLYENV_CODE_LIBRARY_PROBE_HOME
  assert.ok(root && path.basename(root).startsWith('flyenv-original-library-'))
  assert.equal((await fs.stat(root)).mode & 0o077, 0)
  app.setPath('userData', root)
  app.setPath('sessionData', root)
  await app.whenReady()
  const shims = {
    'pinned-store': store,
    '../CodePlayground/languageDetector': 'export const languagesToCheck = ["javascript", "python"]',
    'element-plus': 'export const ElMessageBox = { prompt: async () => ({ value: globalThis.promptValue }) }',
    '@lang/index': 'export const I18nT = key => key',
    '@/util/Index': 'export const uuid = () => "fixture-new-group"',
    '@/core/Base': 'export default { _Confirm: async () => { if (!globalThis.confirmDelete) throw Error("cancelled") } }',
  }
  const bundle = await build({
    stdin: {
      contents: `import codeLibrary from 'pinned-store'; import storage from 'localforage';
        import { nextTick } from 'vue';
        globalThis.probe = { codeLibrary, storage, nextTick, writes: 0 };`,
      resolveDir: original,
    },
    bundle: true, write: false, platform: 'browser', logLevel: 'silent',
    plugins: [{ name: 'isolate-library-dialogs', setup(builder) {
      builder.onResolve({ filter: /.*/ }, args => {
        if (Object.hasOwn(shims, args.path)) return { path: args.path, namespace: 'probe' }
      })
      builder.onLoad({ filter: /.*/, namespace: 'probe' }, args => ({
        contents: shims[args.path], resolveDir: original, loader: 'ts',
      }))
    } }],
  })
  const page = path.join(root, 'fixture.html')
  await fs.writeFile(page, '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'"><title>FlyEnv original library fixture</title>')
  const win = new BrowserWindow({ show: false, webPreferences: {
    sandbox: true, contextIsolation: true, backgroundThrottling: false,
  } })
  try {
    await win.loadFile(page)
    await win.webContents.executeJavaScript(bundle.outputFiles[0].text)
    if (process.argv.includes('--reopen')) {
      const state = await win.webContents.executeJavaScript('probe.storage.getItem("flyenv-code-library")')
      assert.deepEqual(state.group.map(group => group.name), ['新目录', 'Keep'])
      assert.deepEqual(state.items.map(item => item.id), ['loose'])
      console.log('A second original Electron process reopened the same Code Library records.')
      return
    }
    const results = await win.webContents.executeJavaScript(`(async () => {
      const key = 'flyenv-code-library'
      const { codeLibrary: library, storage, nextTick } = probe
      const waitFor = async (label, action) => {
        for (let i = 0; i < 250; i++) {
          const result = await action()
          if (result) return result
          await new Promise(resolve => setTimeout(resolve, 15))
        }
        const stored = await storage.getItem(key)
        throw Error(label + ': ' + JSON.stringify({ writes: probe.writes,
          items: library.items.map(item => item.id), groups: stored?.group?.map(group => group.id) }))
      }
      await storage.setDriver(storage.INDEXEDDB)
      await storage.setItem(key, {
        langs: [{ type: 'python', show: true }], langType: 'python', groupID: 'first', itemID: '',
        group: [{ id: 'first', type: 'python', name: '示例' }, { id: 'second', type: 'python', name: 'Keep' }],
        items: [
          { id: 'inside', groupID: 'first', fromType: 'python', value: 'print("雪")', comment: '旧片段' },
          { id: 'loose', groupID: '', fromType: 'python', value: 'print(1)' },
        ],
      })
      const write = storage.setItem.bind(storage)
      storage.setItem = (...args) => { probe.writes++; return write(...args) }
      library.init()
      await waitFor('load legacy record', () => library.itemID === '' && library.items.length === 2)
      library.onLangChange()
      const selection = library.itemID
      await nextTick()
      library.itemMoveToTop(library.items[1])
      await nextTick()
      library.groupMoveToTop(library.group[1])
      await nextTick()
      const ordered = await waitFor('save ordered entries', async () => {
        const saved = await storage.getItem(key)
        return saved.group[0].id === 'second' && probe.writes === 3 && saved
      })
      const writes = probe.writes
      globalThis.confirmDelete = false
      library.delGroup('python', library.group[1])
      await nextTick()
      const cancelled = library.items.some(item => item.id === 'inside')
      globalThis.confirmDelete = true
      library.delGroup('python', library.group[1])
      await nextTick()
      globalThis.promptValue = '  新目录  '
      library.addGroup('python')
      const reopened = await waitFor('save group edits', async () => {
        const saved = await storage.getItem(key)
        return saved.group[0].id === 'fixture-new-group' && saved
      })
      return { driver: storage.driver(), selection, ordered, cancelled, writes, reopened }
    })()`)
    assert.equal(results.driver, 'asyncStorage')
    assert.equal(results.selection, 'loose')
    assert.deepEqual(results.ordered.items.map(item => item.id), ['loose', 'inside'])
    assert.equal(results.ordered.items[1].value, 'print("雪")')
    assert.equal(results.writes, 3)
    assert.equal(results.cancelled, true)
    assert.equal(results.reopened.group[0].name, '新目录')
    assert.deepEqual(results.reopened.items.map(item => item.id), ['loose'])
    await win.loadFile(page)
    await win.webContents.executeJavaScript(bundle.outputFiles[0].text)
    const reloaded = await win.webContents.executeJavaScript('probe.storage.getItem("flyenv-code-library")')
    assert.deepEqual(reloaded, results.reopened)
    const failedRead = await win.webContents.executeJavaScript(`(async () => {
      const { codeLibrary: library, storage } = probe
      const read = storage.getItem.bind(storage)
      let attempts = 0
      storage.getItem = async key => {
        if (++attempts === 1) throw Error('fixture read failure')
        return read(key)
      }
      library.init()
      await new Promise(resolve => setTimeout(resolve, 15))
      library.init()
      await new Promise(resolve => setTimeout(resolve, 15))
      return { attempts, languages: library.langs.length, stored: await read('flyenv-code-library') }
    })()`)
    assert.equal(failedRead.attempts, 1)
    assert.equal(failedRead.languages, 2)
    assert.deepEqual(failedRead.stored, reloaded)
    console.log('Original Code Library persisted IndexedDB changes, scheduled three writes, and left a failed read without retry.')
  } finally {
    win.destroy()
  }
}

main().then(() => app.exit(0)).catch(error => { console.error(error); app.exit(1) })
