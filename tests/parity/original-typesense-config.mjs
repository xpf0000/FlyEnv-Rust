import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFile, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const [repo, root] = process.argv.slice(2)
const revision = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
assert.equal(execFileSync('git', ['rev-parse', 'HEAD'], { cwd: repo }).toString().trim(), revision)
execFileSync('git', ['diff', '--quiet', revision, '--', 'src/fork/module/Typesense'], { cwd: repo })
global.Server = { BaseDir: root, AppDir: root, Lang: 'en' }
const { default: module } = await import(pathToFileURL(join(repo, 'src/fork/module/Typesense/index.ts')))
module.init()
const ini = await module.initConfig()
const [config, defaults] = module.getConfigFiles()
assert.equal(config.path, ini)
assert.equal(defaults.path, ini + '.default')
const text = await readFile(ini, 'utf8')
assert.equal(text, await readFile(defaults.path, 'utf8'))
assert(text.includes('api-key = xyz'))
assert(text.includes('data-dir = ' + join(root, 'typesense/data')))
assert.deepEqual(module.getLogFiles().map(f => f.path), [join(root, 'typesense/log/typesense.log')])
await writeFile(ini, text + '\n; keep edits\n')
await module.initConfig()
assert.equal(await readFile(ini, 'utf8'), text + '\n; keep edits\n')
assert.equal(await readFile(defaults.path, 'utf8'), text)
