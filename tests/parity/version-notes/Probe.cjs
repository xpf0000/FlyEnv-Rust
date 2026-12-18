const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const { mkdir, writeFile } = require('node:fs/promises')
const { createRequire } = require('node:module')
const path = require('node:path')
const { app, BrowserWindow, session } = require('electron')

const original = process.env.FLYENV_NOTES_ORIGINAL
const privateRoot = process.env.FLYENV_NOTES_PROBE
const variant = process.env.FLYENV_NOTES_FIXTURE
assert(path.basename(privateRoot).startsWith('flyenv-original-version-notes-'))
const profile = path.join(privateRoot, 'original-session')
app.setPath('userData', profile)
app.setPath('sessionData', profile)
app.on('window-all-closed', () => {})

async function bundleOriginal() {
  const { build } = createRequire(path.join(original, 'package.json'))('esbuild')
  const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
  const bundle = await build({
    stdin: {
      contents: `import { setInstalledVersionNote } from '@/util/InstalledVersionNote';
        import { StorageSetAsync } from '@/util/Storage';
        import localForage from 'localforage';
        globalThis.probe = { setInstalledVersionNote, StorageSetAsync, localForage };`,
      resolveDir: original,
    },
    bundle: true,
    write: false,
    platform: 'browser',
    plugins: [{
      name: 'pin-original-notes',
      setup(builder) {
        builder.onResolve({ filter: /^@\/util\/(InstalledVersionNote|Storage|path-browserify)$/ }, ({ path }) => ({
          path: `src/render/${path.slice(2)}.ts`, namespace: 'pinned',
        }))
        builder.onLoad({ filter: /.*/, namespace: 'pinned' }, ({ path: source }) => ({
          contents: execFileSync('git', ['-C', original, 'show', `${pin}:${source}`], { encoding: 'utf8' }),
          loader: 'ts',
          resolveDir: path.dirname(path.join(original, source)),
        }))
      },
    }],
  })
  return bundle.outputFiles[0].text
}

async function writeFixture(variant, items) {
  const { setInstalledVersionNote, StorageSetAsync, localForage } = probe
  const key = 'flyenv-installed-version-notes'
  await StorageSetAsync('other-module-private-settings', { value: 'excluded-other-module' })
  await localForage.setItem('flyenv-llama-cpp-settings-v2', 'excluded-malformed-llama-value')
  if (variant === 'normal') {
    const item = { typeFlag: 'nginx', version: '1.27.5', bin: '/fixture/One Space/bin/./nginx', path: '/fixture/One Space/./' }
    await setInstalledVersionNote(item, '  测试备注  ')
    await setInstalledVersionNote({ ...item, bin: '/fixture/two/bin/nginx', path: '/fixture/two' }, 'Same version, second installation')
    await setInstalledVersionNote(item, 'Separate module identity', 'redis')
    const deleted = { ...item, version: '1.27.4' }
    await setInstalledVersionNote(deleted, 'deleted note')
    await setInstalledVersionNote(deleted, '   ')
  } else if (variant === 'native-import') {
    await setInstalledVersionNote(items[0], 'First installed version')
    await setInstalledVersionNote(items[1], '  实际导入的备注  ')
  } else if (variant === 'expired') {
    await localForage.setItem(key, { expire: 1, data: { discarded: 'expired data' } })
  } else if (variant === 'malformed') {
    await StorageSetAsync(key, ['invalid notes shape'])
  }
  return {
    origin: location.origin,
    driver: localForage.driver(),
    store: `${localForage.config().name}/${localForage.config().storeName}`,
  }
}

async function main() {
  await app.whenReady()
  const page = path.join(profile, 'original-renderer', 'index.html')
  await mkdir(path.dirname(page), { recursive: true })
  await writeFile(page, '<title>Isolated original version notes probe</title>')
  const window = new BrowserWindow({ show: false, webPreferences: { sandbox: true } })
  try {
    assert.equal(window.webContents.session, session.defaultSession)
    await window.loadFile(page)
    await window.webContents.executeJavaScript(await bundleOriginal())
    const items = variant === 'native-import'
      ? JSON.parse(await require('node:fs/promises').readFile(path.join(privateRoot, 'installations.json'), 'utf8')).items
      : []
    const result = await window.webContents.executeJavaScript(`(${writeFixture})(${JSON.stringify(variant)},${JSON.stringify(items)})`)
    assert.deepEqual(result, { origin: 'file://', driver: 'asyncStorage', store: 'localforage/keyvaluepairs' })
    console.log(process.platform, process.arch, 'Electron', process.versions.electron, result.origin, result.store)
  } finally {
    window.destroy()
  }
}

main().then(() => app.quit()).catch((error) => {
  console.error(error)
  app.exit(1)
})
