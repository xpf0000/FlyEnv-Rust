const assert = require('node:assert/strict')
const path = require('node:path')
const { existsSync } = require('node:fs')
const { mkdir, writeFile } = require('node:fs/promises')
const { createRequire } = require('node:module')
const { execFileSync } = require('node:child_process')
const { app, BrowserWindow, session } = require('electron')
const original = process.env.FLYENV_LLAMA_ORIGINAL
const home = process.env.FLYENV_LLAMA_PROBE
const phase = process.env.FLYENV_LLAMA_PHASE
const variant = process.env.FLYENV_LLAMA_FIXTURE || 'normal'
const fixtureSession = path.join(
  home,
  phase === 'write' ? 'original-session' : 'copied-session',
)
assert(path.basename(home).startsWith('flyenv-original-llama-'))
app.setPath('userData', fixtureSession)
app.setPath('sessionData', fixtureSession)
app.on('window-all-closed', () => {})
async function main() {
  await app.whenReady()
  const { build } = createRequire(path.join(original, 'package.json'))(
    'esbuild',
  )
  const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
  const bundle = await build({
    stdin: {
      contents:
        "import * as host from 'pinned-storage';import { ProfilesRepository } from 'pinned-profiles';import localForage from 'localforage';globalThis.probe = {host,ProfilesRepository,localForage};",
      resolveDir: original,
    },
    bundle: true,
    write: false,
    platform: 'browser',
    logLevel: 'silent',
    plugins: [
      {
        name: 'pinned',
        setup(b) {
          const paths = {
            'pinned-storage': 'src/render/util/Storage.ts',
            'pinned-profiles': 'plugins/llamacpp/render/profiles.ts',
          }
          b.onResolve({ filter: /^pinned-/ }, (args) => ({
            path: args.path,
            namespace: 'pin',
          }))
          b.onLoad({ filter: /.*/, namespace: 'pin' }, (args) => ({
            contents: execFileSync(
              'git',
              ['-C', original, 'show', pin + ':' + paths[args.path]],
              { encoding: 'utf8' },
            ),
            loader: 'ts',
            resolveDir: path.join(original, path.dirname(paths[args.path])),
          }))
        },
      },
    ],
  })
  const page = path.join(
    fixtureSession,
    'different-bundle-folder',
    'index.html',
  )
  await mkdir(path.dirname(page), { recursive: true })
  await writeFile(page, '<title>Isolated llama.cpp probe</title>')
  const win = new BrowserWindow({
    show: false,
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true,
      webSecurity: true,
    },
  })
  try {
    assert.equal(win.webContents.session, session.defaultSession)
    await win.loadFile(page)
    await win.webContents.executeJavaScript(bundle.outputFiles[0].text)
    async function run({ phase, variant }) {
      const { host, localForage, ProfilesRepository } = probe
      const keys = [
        'flyenv-llama-cpp-models',
        'flyenv-llama-cpp-settings',
        'flyenv-llama-cpp-settings-v2',
      ]
      const file = {
        repoId: 'dummy/test',
        revision: 'main',
        path: 'a.gguf',
        localPath: '/fixture/example/a.gguf',
        size: 64,
        downloadedAt: 1,
        standalone: true,
        license: 'excluded-fixture-license',
      }
      let config
      if (phase === 'write') {
        await host.StorageSetAsync(keys[0], [file])
        await host.StorageSetAsync(keys[1], {
          profile: { contextSize: 2468, port: 9086, apiKeyFile: '/fixture/secrets/key.txt' },
          selectedModel: file,
        })
        await localForage.setItem('different-plugin-password', 'excluded-other-plugin')
        if (variant === 'normal') {
          const repository = new ProfilesRepository({
            get: host.StorageGetAsync,
            set: host.StorageSetAsync,
          })
          config = await repository.load(await host.StorageGetAsync(keys[0]))
          Object.values(config.modelProfiles)[0].extraArgsText = '--hf-token=excluded-inline-token'
          await host.StorageSetAsync(keys[2], config)
        } else if (variant === 'expired') {
          await localForage.setItem(keys[2], { expire: 1, data: { outdated: true } })
        } else if (variant === 'invalid') {
          await localForage.setItem(keys[2], { data: { schemaVersion: 2, revision: 0 } })
        } else if (variant === 'malformed') {
          await localForage.setItem(keys[2], { schemaVersion: 2, revision: 0 })
        }
      } else {
        config = await host.StorageGetAsync(keys[2])
      }
      return {
        origin: location.origin,
        driver: localForage.driver(),
        db: localForage.config().name,
        store: localForage.config().storeName,
        keys: await localForage.keys(),
        wrappers: await Promise.all(keys.map((k) => localForage.getItem(k))),
        v2: config,
      }
    }
    const result = await win.webContents.executeJavaScript(
      '(' + run.toString() + ')(' + JSON.stringify({ phase, variant }) + ')',
    )
    assert.equal(result.driver, 'asyncStorage')
    assert.equal(result.db, 'localforage')
    assert.equal(result.store, 'keyvaluepairs')
    assert.equal(result.origin, 'file://')
    assert.equal(result.wrappers[0].data[0].repoId, 'dummy/test')
    assert.equal(result.wrappers[1].data.selectedModel.path, 'a.gguf')
    if (variant === 'normal') {
      assert.equal(result.v2.initialBase.contextSize, 2468)
      assert.equal(result.wrappers[2].data.selectedModelKey, '["dummy/test","main","a.gguf"]')
    }
    const logicalDb = path.join(
      fixtureSession,
      'IndexedDB',
      'file__0.indexeddb.leveldb',
    )
    assert(existsSync(logicalDb))
    console.log(
      'fixture stage=' +
        phase +
        ' db=' +
        path.relative(fixtureSession, logicalDb) +
        ' origin=' +
        result.origin +
        ' id=' +
        result.db +
        '/' +
        result.store +
        ' keys=' +
        JSON.stringify(result.keys),
    )
  } finally {
    win.destroy()
  }
}
main()
  .then(() => app.quit())
  .catch((e) => {
    console.error(e)
    app.exit(1)
  })
