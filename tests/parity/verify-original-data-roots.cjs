// Execute the original Electron entry's path setup and runtime selection in a private fixture.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const fs = require('node:fs')
const { createRequire } = require('node:module')
const os = require('node:os')
const path = require('node:path')
const vm = require('node:vm')

const repo = path.resolve(process.argv[2] ?? '../FlyEnv')
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
assert.equal(execFileSync('git', ['-C', repo, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(), pin)
execFileSync('git', ['-C', repo, 'diff', '--quiet', pin, '--', 'src/main/index.ts', 'src/main/utils/RunPath.ts'])
const ts = createRequire(path.join(repo, 'package.json'))('typescript')
const compile = file => ts.transpileModule(fs.readFileSync(path.join(repo, file), 'utf8'), {
  compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, esModuleInterop: true },
}).outputText
const entry = compile('src/main/index.ts')
const runtime = compile('src/main/utils/RunPath.ts')

function boot({ platform, paths, env = {}, production = true, exists = fs.existsSync }) {
  const io = platform === 'win32' ? path.win32 : path.posix
  const state = { ...paths }
  const global = {}
  const modules = {
    electron: { app: { getPath: name => state[name], setPath: (name, value) => { state[name] = value } } },
    path: io,
    'node:path': io,
    'node:fs': { existsSync: exists },
    'electron-is': { production: () => production, dev: () => !production },
    '@shared/utils': {
      isMacOS: () => platform === 'darwin',
      isWindows: () => platform === 'win32',
      isLinux: () => platform === 'linux',
    },
    './Launcher': class { },
    './utils/AppRuntimePath': { getElectronResourcePath: name => io.join(state.resources, name) },
  }
  const load = source => {
    const exports = {}
    const evaluate = vm.runInNewContext(`(function (require, exports) { ${source}\n})`, {
      process: { env }, global, __static: global.__static,
    })
    evaluate(name => {
      assert.ok(Object.hasOwn(modules, name), name)
      return modules[name]
    }, exports)
    return exports
  }
  load(entry)
  return { userData: state.userData, sessionData: state.sessionData, runtime: load(runtime).DetermineRunPath() }
}

const lab = fs.mkdtempSync(path.join(os.tmpdir(), 'flyenv-original-layout-'))
try {
  const library = path.join(lab, 'Library')
  const appData = path.join(library, 'Application Support')
  const paths = { appData, userData: path.join(appData, 'FlyEnv'), resources: path.join(lab, 'resources') }
  const mac = args => boot({ platform: 'darwin', paths, ...args })
  assert.equal(mac({}).runtime, path.join(library, 'FlyEnv'))
  const oldUserData = path.join(appData, 'PhpWebStudy')
  const oldRuntime = path.join(library, 'PhpWebStudy')
  fs.mkdirSync(oldUserData, { recursive: true })
  assert.deepEqual(mac({}), { userData: oldUserData, sessionData: oldUserData, runtime: path.join(library, 'FlyEnv') })
  fs.mkdirSync(path.join(library, 'FlyEnv'))
  fs.mkdirSync(oldRuntime, { recursive: true })
  const oldConfig = path.join(oldUserData, 'user.json')
  const marker = '{"setup":{"common":{"showItem":{"Redis":false}}}}\n'
  fs.writeFileSync(oldConfig, marker)
  assert.deepEqual(mac({}), { userData: oldUserData, sessionData: oldUserData, runtime: oldRuntime })
  const override = path.join(lab, 'explicit')
  assert.deepEqual(mac({ env: { FLYENV_DATA_ROOT: override } }),
    { userData: oldUserData, sessionData: oldUserData, runtime: override })
  assert.equal(fs.readFileSync(oldConfig, 'utf8'), marker)

  const edge = 'D:\\portable'
  const winAppData = 'C:\\fixture\\Roaming'
  const winPaths = { exe: 'D:\\stack\\App\\FlyEnv.exe', appData: winAppData,
    userData: path.win32.join(winAppData, 'FlyEnv'), resources: 'D:\\src\\out\\main' }
  const portableOld = path.win32.join(edge, 'PhpWebStudy-Data')
  const portableNew = path.win32.join(edge, 'FlyEnv-Data')
  const legacyRoaming = path.win32.join(winAppData, 'PhpWebStudy')
  const windows = args => boot({ platform: 'win32', paths: winPaths, ...args })
  assert.deepEqual(windows({ env: { PORTABLE_EXECUTABLE_DIR: edge }, exists: file => file === portableOld }),
    { userData: portableNew, sessionData: portableNew, runtime: portableOld })
  for (const target of ['D:/stack/PhpWebStudy-Data', 'D:/PhpWebStudy-Data']) {
    assert.deepEqual(windows({ exists: file => file === legacyRoaming || file === target }),
      { userData: legacyRoaming, sessionData: legacyRoaming, runtime: target })
  }
  assert.equal(windows({ exists: () => false }).runtime, 'D:/stack/FlyEnv-Data')

  const linuxPaths = { ...paths, userData: path.join(lab, 'config/FlyEnv') }
  assert.deepEqual(boot({ platform: 'linux', paths: linuxPaths }),
    { userData: linuxPaths.userData, sessionData: undefined, runtime: linuxPaths.userData })
  assert.equal(boot({ platform: 'linux', paths: linuxPaths, env: { FLYENV_DATA_ROOT: override } }).runtime, override)
  console.log('Pinned macOS/Linux root selection and simulated Windows installed/portable layouts passed.')
} finally {
  fs.rmSync(lab, { recursive: true, force: true })
}
