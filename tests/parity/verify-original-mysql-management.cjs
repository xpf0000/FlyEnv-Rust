// Run the pinned fork's SQL and dump methods against a disposable local server.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const fs = require('node:fs')
const files = require('node:fs/promises')
const { createRequire } = require('node:module')
const path = require('node:path')
const { pathToFileURL } = require('node:url')
const vm = require('node:vm')

const [repo, family, bin, version, root, portText] = process.argv.slice(2)
const port = Number(portText)
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
const moduleDir = family === 'mariadb' ? 'Mariadb' : 'Mysql'
const fork = `src/fork/module/${moduleDir}/index.ts`
const account = 'src/fork/module/Mysql/AccountSession.ts'
const dump = 'src/fork/module/Mysql/DatabaseDump.ts'
const forkPromise = 'src/shared/ForkPromise.ts'
const versions = 'src/shared/compare-versions.ts'

assert.ok(['mysql', 'mariadb'].includes(family))
assert.ok(port > 1024 && port <= 65535 && port !== 3306)
assert.equal(fs.realpathSync(root), root)
assert.ok(path.basename(root).startsWith('flyenv-sql-'))
assert.equal(execFileSync('git', ['-C', repo, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(), pin)
execFileSync('git', ['-C', repo, 'diff', '--quiet', pin, '--', fork, account, dump, forkPromise, versions])

const originalRequire = createRequire(path.join(repo, 'package.json'))
const { transformSync } = originalRequire('esbuild')
const { createConnection } = originalRequire('mysql2/promise')
const global = { Server: { MysqlDir: root, MariaDBDir: root } }
const localModules = {
  './AccountSession': account,
  '../Mysql/AccountSession': account,
  './DatabaseDump': dump,
  '../Mysql/DatabaseDump': dump,
  '@shared/ForkPromise': forkPromise,
  '@shared/compare-versions': versions,
}
const stubs = {
  '../Base': { Base: class {} },
  '../../Fn': { readFile: files.readFile, mkdirp: dir => files.mkdir(dir, { recursive: true }) },
  '@lang/runtime': { I18nT: key => key },
  '@shared/utils': { isWindows: () => false },
  './MacPortsResources': {},
  '../Mysql/MacPortsResources': {},
  '@shared/ServiceStopContext': {},
  '@shared/Process': {},
  '@shared/StopProcessList': {},
  '@shared/ProcessSnapshot': {},
  '@shared/EnvSync': {},
  '../../util/ServiceStart': {},
  '../../TaskQueue': {},
}

function load(relative) {
  const filename = path.join(repo, relative)
  const code = transformSync(fs.readFileSync(filename, 'utf8'), {
    sourcefile: filename,
    loader: 'ts',
    format: 'cjs',
    target: 'node22',
    define: { 'import.meta.url': JSON.stringify(pathToFileURL(filename).href) },
  }).code
  const module = { exports: {} }
  const evaluate = vm.runInNewContext(`(function (require, module, exports) { ${code}\n})`, {
    global, process, console: { log() {} },
  }, { filename })
  evaluate(name => {
    if (Object.hasOwn(localModules, name)) return load(localModules[name])
    if (Object.hasOwn(stubs, name)) return stubs[name]
    return originalRequire(name)
  }, module, module.exports)
  return module.exports
}

const connect = (user, password) => createConnection({
  host: '127.0.0.1', port, user, password, charset: 'utf8mb4_general_ci', connectTimeout: 4000,
})

async function verify() {
  let checkpoint = 'connect to isolated profile'
  let admin
  try {
    admin = await connect('root', 'root')
    const [[server]] = await admin.query('SELECT @@datadir AS datadir, @@port AS port')
    const series = version.split('.').slice(0, 2).join('.')
    assert.equal(fs.realpathSync(server.datadir), path.join(root, `data-${series}`))
    assert.equal(Number(server.port), port)
    const provider = load(fork).default
    const installation = { bin, version, rootPassword: 'root' }

    checkpoint = 'configure account and collation'
    await admin.query("SET GLOBAL sql_mode = 'NO_ENGINE_SUBSTITUTION,NO_BACKSLASH_ESCAPES'")
    const form = {
      database: 'v1_account_fixture', user: 'v1_account_owner',
      password: 'synthetic\\value', charset: 'utf8mb4', collation: 'utf8mb4_bin',
    }
    assert.equal((await provider.addDatabase(installation, form)).userExists, false)
    const [[created]] = await admin.query('SELECT DEFAULT_COLLATION_NAME AS collation FROM information_schema.SCHEMATA WHERE SCHEMA_NAME = ?', [form.database])
    assert.equal(created.collation, form.collation)
    const [[modes]] = await admin.query('SELECT @@global.sql_mode AS mode')
    assert.ok(modes.mode.split(',').includes('NO_BACKSLASH_ESCAPES'))
    const user = await connect(form.user, form.password)
    try {
      await user.query('CREATE TABLE ??.fixture (value VARCHAR(32))', [form.database])
      await user.query('INSERT INTO ??.fixture VALUES (?)', [form.database, '雪🙂'])
      await assert.rejects(user.query('SELECT i FROM isolated.t'), { code: 'ER_TABLEACCESS_DENIED_ERROR' })
    } finally {
      await user.end()
    }

    checkpoint = 'list account and rotate password'
    const listing = await provider.getDatabasesWithUsers(installation)
    assert.ok(listing.list.some(row => row.name === form.database && row.users.includes(form.user)))
    assert.ok(listing.list.every(row => row.name !== 'mysql'))
    const updated = { ...form, password: `${form.password}\\rotated` }
    assert.equal((await provider.addDatabase(installation, updated)).userExists, true)
    let rejected
    try {
      await assert.rejects(async () => { rejected = await connect(form.user, form.password) }, {
        code: 'ER_ACCESS_DENIED_ERROR',
      })
    } finally {
      await rejected?.end()
    }
    const rotated = await connect(form.user, updated.password)
    await rotated.end()

    checkpoint = 'dump both healthy schemas around one missing schema'
    await assert.rejects(async () => provider.backupDatabase(installation, [form.database], 'relative'))
    const backup = path.join(root, 'backup files')
    const errors = await provider.backupDatabase(installation, [form.database, 'v1_missing', 'isolated'], backup)
    assert.equal(errors.length, 1)
    const entries = await files.readdir(backup)
    assert.equal(entries.length, 2)
    assert.ok(entries.some(name => /^isolated-backup-.*\.sql$/.test(name)))
    const restoredFile = entries.find(name => /^v1_account_fixture-backup-.*\.sql$/.test(name))
    assert.ok(restoredFile)

    checkpoint = 'verify the published dump before fresh-instance restore'
    const payload = await files.readFile(path.join(backup, restoredFile))
    assert.ok(payload.length > 0)
    assert.ok(!payload.includes(Buffer.from(form.password)))
    const tracksGtid = payload.includes(Buffer.from('SET @@GLOBAL.GTID_PURGED'))
    console.log(`${family} ${version}: original account, collation, rotation, partial backup (GTID=${tracksGtid})`)
  } catch (error) {
    // SQL client errors can include complete query text. Report only the checkpoint and error code.
    console.error(`${family} ${version}: ${checkpoint}: ${error.code ?? error.name}`)
    process.exitCode = 1
  } finally {
    await admin?.end()
  }
}

verify()
