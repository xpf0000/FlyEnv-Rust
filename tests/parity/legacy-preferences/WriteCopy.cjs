// Write a disposable user.json using the fixed original main-process owner.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const { existsSync, readFileSync, realpathSync } = require('node:fs')
const { createRequire } = require('node:module')
const { join, basename, dirname } = require('node:path')
const { pathToFileURL } = require('node:url')
const electron = require('electron')

const original = realpathSync(process.argv[2])
const profile = realpathSync(process.argv[3])
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
assert.equal(basename(profile), 'original-profile')
assert.match(basename(dirname(profile)), /^flyenv-legacy-preferences-[a-z0-9_]+$/)
assert(!existsSync(join(profile, 'user.json')))
electron.app.setPath('userData', profile)
electron.app.setPath('sessionData', profile)
const originalRequire = createRequire(join(original, 'package.json'))
const ts = originalRequire('typescript')

electron.app.whenReady().then(async () => {
  const modules = {
    electron,
    'electron-store': (await import(pathToFileURL(originalRequire.resolve('electron-store')))).default,
    'node:fs': require('node:fs'),
    'node:path': require('node:path'),
  }
  const sources = {
    '@shared/ModuleOnboarding': 'src/shared/ModuleOnboarding.ts',
    '@shared/WindowsHelperState': 'src/shared/WindowsHelperState.ts',
    './ModuleOnboardingConfig': 'src/main/core/ModuleOnboardingConfig.ts',
  }
  function read(path) {
    const source = execFileSync('git', ['-C', original, 'show', pin + ':' + path], { encoding: 'utf8' })
    const compiled = ts.transpileModule(source, { compilerOptions: {
      module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, esModuleInterop: true,
    } }).outputText
    const exported = {}
    const load = id => {
      if (Object.hasOwn(modules, id)) return modules[id]
      assert(Object.hasOwn(sources, id), id)
      return modules[id] = read(sources[id])
    }
    new Function('require', 'exports', compiled)(load, exported)
    return exported
  }
  const ConfigManager = read('src/main/core/ConfigManager.ts').default
  const settings = new ConfigManager()
  settings.setConfig('setup.lang', 'zh')
  settings.setConfig('setup.theme', 'dark')
  settings.completeModuleOnboarding({ nginx: false, hosts: true })
  if (process.argv[4]) {
    const fixture = realpathSync(process.argv[4])
    assert.equal(dirname(fixture), dirname(profile))
    const { items } = JSON.parse(readFileSync(fixture, 'utf8'))
    settings.setConfig('setup.nginx.dirs', items.map(item => item.path))
    settings.setConfig('server.nginx.current', items[1])
  }
  assert.equal(settings.getConfig('moduleOnboardingVersion'), 1)
  assert(existsSync(join(profile, 'user.json')))
  electron.app.exit(0)
}).catch(error => {
  console.error(error)
  electron.app.exit(1)
})
