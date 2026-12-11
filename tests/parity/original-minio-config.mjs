import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFile, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const [repo, root] = process.argv.slice(2)
const revision = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
assert.equal(execFileSync('git', ['rev-parse', 'HEAD'], {cwd: repo}).toString().trim(), revision)
execFileSync('git', ['diff', '--quiet', revision, '--', 'src/fork/module/Minio', 'src/shared/ServiceWebAddress.ts'], {cwd: repo})
global.Server = {BaseDir: root, AppDir: root, Lang: 'en'}
const {default: owner} = await import(pathToFileURL(join(repo, 'src/fork/module/Minio/index.ts')))
const {httpUrlFromAddress, readConfigValue} = await import(pathToFileURL(join(repo, 'src/shared/ServiceWebAddress.ts')))
owner.init()
const live = await owner.initConfig()
assert.equal(await readFile(live, 'utf8'), '')
assert.deepEqual(owner.getConfigFiles(), [{name: 'minio.conf', path: live}])
assert.deepEqual(owner.getLogFiles(), [])
const release = 'RELEASE.2026-04-17T00-00-00Z'
assert.deepEqual(owner.getLogFiles({version: release}).map(f => f.path),
  ['out','error'].map(stream => join(root, 'minio', `minio-${release}-start-${stream}.log`)))
const config = 'MINIO_ADDRESS="127.0.0.1:14567"\r\nMINIO_CONSOLE_ADDRESS="14568"\r\nMINIO_SITE_COMMENT="local=a=b"\r\n'
await writeFile(live, config)
await owner.initConfig()
assert.equal(await readFile(live, 'utf8'), config)
assert.equal(readConfigValue(config, 'MINIO_SITE_COMMENT'), 'local=a=b')
assert.equal(httpUrlFromAddress(readConfigValue(config, 'MINIO_CONSOLE_ADDRESS'), '127.0.0.1:9001'), 'http://127.0.0.1:14568/')
