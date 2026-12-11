import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFile, writeFile } from 'node:fs/promises'
import { dirname, join } from 'node:path'
import { pathToFileURL } from 'node:url'

const [repo, root, bin, version] = process.argv.slice(2)
const revision = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
assert.equal(execFileSync('git', ['rev-parse', 'HEAD'], { cwd: repo }).toString().trim(), revision)
execFileSync('git', ['diff', '--quiet', revision, '--', 'src/fork/module/RabbitMQ'], { cwd: repo })
const { default: rabbit } = await import(pathToFileURL(join(repo, 'src/fork/module/RabbitMQ/index.ts')))
global.Server = { BaseDir: root, AppDir: root, Lang: 'en' }
rabbit.init()
const item = { version, bin, path: dirname(dirname(bin)), typeFlag: 'rabbitmq' }
const path = await rabbit.initConfig(item)
const major = version.split('.')[0]
const conf = await readFile(path, 'utf8')
const defaults = join(root, 'rabbitmq', `rabbitmq-${major}-default.conf`)
assert.equal(conf, await readFile(defaults, 'utf8'))
assert(conf.includes('NODENAME=rabbit@localhost'))
assert.equal(await readFile(join(root, 'rabbitmq', `enabled_plugins-${major}`), 'utf8'), '[rabbitmq_management].')
await writeFile(path, conf + '\n# local override\n')
await rabbit.initConfig(item)
assert((await readFile(path, 'utf8')).endsWith('# local override\n'))
assert.equal(conf, await readFile(defaults, 'utf8'))
