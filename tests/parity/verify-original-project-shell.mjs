// macOS only. Never load an existing profile, project file or data directory.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { stripTypeScriptTypes } from 'node:module'
import { dirname, join, resolve } from 'node:path'
import { setImmediate as nextTurn } from 'node:timers/promises'
import { runInNewContext } from 'node:vm'

assert.equal(process.platform, 'darwin')
const original = resolve(process.argv[2] ?? '../FlyEnv')
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
const home = await mkdtemp('/private/tmp/flyenv-original-project-shell-')
const env = { HOME: home, TMPDIR: home, ZDOTDIR: home, LC_ALL: 'C', PATH: '/usr/bin:/bin:/usr/sbin:/sbin' }
const show = file => execFileSync('/usr/bin/git', ['-C', original, 'show', pin + ':' + file], { env, encoding: 'utf8' })
const contents = file => readFile(file, 'utf8')
const mkdirp = path => mkdir(path, { recursive: true })
const data = join(home, 'Library/FlyEnv')
const profile = join(home, '.zshrc')
const list = join(data, 'bin/.flyenv.dir')
const loader = join(data, 'server/shell/flyenv.sh')
const legacy = join(home, 'Library/PhpWebStudy/bin/.flyenv.dir')
const fixture = join(home, 'static')
const a = join(home, 'allow space')
const b = join(home, 'other')
const c = join(home, 'old')
const paths = [a, b, c, a + '-copy', join(a, 'child')]

try {
  const script = show('static/sh/macOS/fly-env.sh')
  await mkdirp(join(fixture, 'sh'))
  await writeFile(join(fixture, 'sh/fly-env.sh'), script)
  for (const dir of paths) await mkdirp(dir)
  // Run the pinned classes with fixture storage/IPC. Only the test shell below sources a file.
  const code = [
    'src/shared/ForkPromise.ts',
    'src/fork/module/Tool/shellProfiles.ts',
    'src/fork/module/Tool/init.ts',
    'src/render/components/LanguageProjects/Project.ts',
  ].map(file => stripTypeScriptTypes(show(file))
    .replace(/^import [^'"]+from '[^']+'\s*$/gm, '')
    .replace(/^export /gm, '')).join('\n')
  let stored = null
  let ready = true
  let readFailed = false
  let failOneSync = false
  let shellCalls = 0
  let sync = Promise.resolve()
  const errors = []
  const server = { UserHome: home, Static: fixture, BaseDir: join(data, 'server'), AppDir: join(data, 'app') }
  const tools = runInNewContext(code + '\n;({ Project, initAllowDir, initFlyEnvSH })', {
    global: { Server: server },
    window: { Server: { isWindows: false } },
    dirname, join, existsSync, mkdirp, readFile, writeFile,
    readFileByRoot: contents, writeFileByRoot: writeFile, isMacOS: () => true,
    fs: { existsSync, readFile: contents, writeFile },
    performanceDiagnosticNow: () => 0, performanceDiagnosticElapsed: () => 0,
    measurePerformanceStep: (_, operation) => operation(), writePerformanceLog: () => {},
    MessageError: error => errors.push(error), I18nT: key => key, Base: { _Confirm: async () => true },
    ensureDataDirectoryReady: async () => ready,
    localForage: {
      getItem: async key => {
        assert.equal(key, 'flyenv-projects-dirs')
        if (readFailed) throw Error('fixture read failed')
        return structuredClone(stored)
      },
      setItem: async (key, value) => {
        if (key === 'flyenv-projects-dirs') stored = structuredClone(value)
      },
    },
    ShellInitController: {
      syncAllowedDirs: async dirs => {
        if (failOneSync) {
          failOneSync = false
          throw Error('fixture sync failed')
        }
        sync = Promise.resolve(tools.initAllowDir(dirs))
        await sync
      },
      ensure: async () => {
        shellCalls++
        try { return await tools.initFlyEnvSH() } catch { return undefined }
      },
    },
  })
  const bun = new tools.Project('bun')
  const deno = new tools.Project('deno')
  const item = path => ({ path, id: 'sample' })

  assert.equal(await bun.initDirs(), true)
  assert(!existsSync(list))
  stored = []
  assert.equal(await bun.initDirs(), true)
  assert.equal(await contents(list), '')
  stored = [c, a]
  assert.equal(await bun.initDirs(), true)
  assert.equal(await contents(list), [c, a].join('\n'))
  assert(!existsSync(profile) && !existsSync(loader))
  ready = false
  assert.equal(await bun.setDirEnv(item(b)), false)
  assert(!existsSync(join(b, '.flyenv')))
  assert.equal(shellCalls, 0)
  ready = true

  failOneSync = true
  assert.equal(await bun.setDirEnv(item(b)), false)
  assert.equal(shellCalls, 0)
  assert.deepEqual(stored, [c, a])
  assert.equal(await contents(list), [c, a].join('\n'))

  // A directory in place of the profile triggers a real read failure even as root.
  await mkdir(profile)
  await assert.rejects(async () => { await tools.initFlyEnvSH() }, /\.zshrc/)
  assert.equal(await bun.setDirEnv(item(b)), false)
  assert.deepEqual(stored, [c, a])
  assert.equal(await contents(list), [c, a].join('\n'))
  assert.equal(await contents(join(b, '.flyenv')), '')
  assert.equal(await bun.setDirEnv(item(a)), false)
  assert.deepEqual(stored, [c, a])
  await rm(profile, { recursive: true })
  await tools.initFlyEnvSH()
  const line = 'source "' + loader + '"'
  assert.equal((await contents(profile)).trim(), line)
  const keep = '# source "/old/Resources/helper/flyenv.sh"'
  await writeFile(profile, [keep, 'source "/old/resources/helper/flyenv.sh"',
    'source "/old/Resources/helper/flyenv.sh"', 'export EDITOR=vi'].join('\n'))
  await tools.initFlyEnvSH()
  const updated = await contents(profile)
  await tools.initFlyEnvSH()
  assert.equal(await contents(profile), updated)
  assert.deepEqual(updated.split('\n').filter(Boolean), [keep, 'export EDITOR=vi', line])
  assert.equal(await contents(loader), script)
  const escapedHome = join(home, 'escape')
  await mkdirp(escapedHome)
  server.UserHome = escapedHome
  server.BaseDir = join(escapedHome, 'space $x `x` "x" \\')
  await tools.initFlyEnvSH()
  const escaped = join(server.BaseDir, 'shell/flyenv.sh').replace(/[\\`"$]/g, ch => '\\' + ch)
  assert.equal((await contents(join(escapedHome, '.zshrc'))).trim(), 'source "' + escaped + '"')
  server.UserHome = home
  server.BaseDir = join(data, 'server')
  assert(!existsSync(join(home, '.bashrc')))
  console.log('PASS macOS sync, data gate, failed profile rollback, legacy lines and idempotency')

  // Record original hazards as observations. Do not require the Rust port to lose grants.
  assert.equal(await deno.initDirs(), true)
  assert.equal(await bun.setDirEnv(item(b)), true)
  assert.deepEqual(stored, [c, a, b])
  assert.equal(await deno.setDirEnv(item(a)), true)
  assert.deepEqual(stored, [c, a]) // stale module instance overwrote b
  const shared = { ...item(a), stop: async () => false }
  bun.project = [item(a)]
  deno.project = [shared]
  const beforeDelete = shellCalls
  deno.delProject(0)
  await nextTurn()
  assert.equal(deno.project.length, 1)
  assert.deepEqual(stored, [c, a])
  shared.stop = async () => true
  deno.delProject(0)
  await nextTurn()
  await sync
  assert.equal(deno.project.length, 0)
  assert.equal(bun.project[0].path, a)
  assert.deepEqual(stored, [c]) // shared grant removed
  assert.equal(await contents(list), c)
  assert.equal(shellCalls, beforeDelete)
  assert(existsSync(join(a, '.flyenv')))
  readFailed = true
  assert.equal(await bun.initDirs(), false)
  assert.equal(await contents(list), c)
  readFailed = false
  assert.equal(await bun.setDirEnv(item(b)), true)
  assert.deepEqual(stored, [b]) // list was reset in memory on read error
  assert.deepEqual(errors, [])
  console.log('OBSERVED original losses on stale instance, shared deletion and save after failed read')

  for (const dir of paths) await writeFile(join(dir, '.flyenv'), 'print -r -- "$PWD" >> "$HOME/seen"\n')
  await mkdirp(dirname(legacy))
  await writeFile(legacy, c)
  await tools.initAllowDir('other\n' + a + '/\r\n' + b + '-absent')
  execFileSync('/bin/zsh', ['-dfc', [
    'source "$HOME/Library/FlyEnv/server/shell/flyenv.sh"',
    'cd "$HOME/allow space/child"',
    'cd "$HOME/allow space-copy"',
    'cd "$HOME/other"',
    'cd "$HOME/old"',
    'cd "$HOME/allow space"',
    'print -n > "$HOME/Library/FlyEnv/bin/.flyenv.dir"',
    'cd "$HOME/other"',
    'cd "$HOME/allow space"',
    'print -rn -- "$HOME/other" > "$HOME/Library/FlyEnv/bin/.flyenv.dir"',
    'cd "$HOME/other"',
    'rm -- "$HOME/Library/FlyEnv/bin/.flyenv.dir"',
    'cd "$HOME/old"',
    'rm -- "$HOME/Library/PhpWebStudy/bin/.flyenv.dir"',
    'cd "$HOME/other"',
    'cd "$HOME/old"',
  ].join('\n')], { env, cwd: a })
  assert.deepEqual((await contents(join(home, 'seen'))).trim().split('\n'), [a, a, b, c])
  console.log('PASS pinned zsh loader, exact initial/chpwd matches, empty revocation, legacy fallback')
} finally {
  await rm(home, { recursive: true, force: true })
}
