// Run the original Node manager's exact npm-check-updates call against an isolated registry.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const { once } = require('node:events')
const fs = require('node:fs')
const http = require('node:http')
const net = require('node:net')
const path = require('node:path')

const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'

function launch() {
  const original = path.resolve(process.argv[2] || path.join(__dirname, '../../../../FlyEnv'))
  const root = fs.realpathSync(fs.mkdtempSync('/tmp/flyenv-node-updates-'))
  try {
    const env = { HOME: root, TMPDIR: root, PREFIX: root, PATH: '/usr/bin:/bin' }
    const source = file => execFileSync('git', ['-C', original, 'show', pin + ':' + file],
      { env, encoding: 'utf8' })
    assert.match(source('src/fork/module/Node/index.ts'), /packageJsonUpdate\([^]*?run\(\{\s*packageFile: file,\s*cwd\s*\}\)/)
    const version = source('yarn.lock').match(/^npm-check-updates@\^18\.0\.1:\s+version "([^"]+)"/m)?.[1]
    assert.equal(version, '18.3.1')
    const ncu = path.join(original, 'node_modules/npm-check-updates')
    assert.equal(JSON.parse(fs.readFileSync(path.join(ncu, 'package.json'), 'utf8')).version, version)
    execFileSync(process.execPath, [__filename, '--isolated', ncu], {
      cwd: root, env, stdio: 'inherit', timeout: 20000
    })
  } finally {
    fs.rmSync(root, { recursive: true, force: true })
  }
}

async function probe(ncu) {
  const root = process.cwd()
  assert.match(root, /^\/(private\/)?tmp\/flyenv-node-updates-[a-zA-Z0-9]+$/)
  const requests = []
  let current = '2.3.4'
  let busy = 0
  let peak = 0
  // Hold the first wave until all eight slots fill, independent of scheduler timing.
  let release
  const firstWave = new Promise(resolve => { release = resolve })
  const server = http.createServer(async (request, response) => {
    requests.push(request.url)
    const name = decodeURIComponent(request.url.split('/').pop())
    peak = Math.max(peak, ++busy)
    if (requests.length === 1) setTimeout(release, 2000).unref()
    if (busy === 8) setTimeout(release, 30)
    await firstWave
    busy--
    response.setHeader('Content-Type', 'application/json')
    if (name === 'absent') {
      response.statusCode = 404
      return response.end(JSON.stringify({ error: 'missing' }))
    }
    const latest = name.startsWith('preview') ? '3.0.0-beta.2' : current
    const versions = {}
    for (const version of ['1.0.0', '1.5.1', current, '2.7.3', latest]) {
      versions[version] = { name, version }
    }
    response.end(JSON.stringify({ name, 'dist-tags': { latest }, versions }))
  })
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  try {
    const { port } = server.address()
    const registry = 'http://127.0.0.1:' + port
    // The pinned npm adapter uses fs.readFileSync for npmrc and net.Socket for HTTP.
    const connect = net.Socket.prototype.connect
    const read = fs.readFileSync
    const blocked = []
    net.Socket.prototype.connect = function (...args) {
      const options = Array.isArray(args[0]) ? args[0][0] : args[0]
      if (options.host !== '127.0.0.1' || Number(options.port) !== port) {
        blocked.push('unexpected connection')
        throw Error('Only the fixture registry is allowed')
      }
      return connect.apply(this, args)
    }
    fs.readFileSync = function (file, ...args) {
      if (/(npmrc|yarnrc)/.test(file) && !path.resolve(file).startsWith(root + '/')) {
        blocked.push('external config')
        throw Error('External configuration is forbidden')
      }
      return read.call(this, file, ...args)
    }
    process.env.npm_config_registry = registry + '/base/'
    for (const dir of ['project', 'bin', 'other']) fs.mkdirSync(dir)
    fs.writeFileSync('project/.npmrc', 'registry=' + registry + '/project\n@org:registry=' + registry + '/scope\n')
    fs.writeFileSync('bin/.npmrc', 'registry=' + registry + '/cwd/\n')
    fs.writeFileSync('other/.npmrc', 'registry=' + registry + '/other/\n')
    const { run } = require(ncu)
    async function check(data, cwd, dir = 'project') {
      requests.length = 0
      const packageFile = path.join(root, dir, 'package.json')
      const text = typeof data === 'string' ? data : JSON.stringify(data)
      if (data === null) fs.unlinkSync(packageFile)
      else fs.writeFileSync(packageFile, text)
      try {
        return await run({ packageFile, cwd })
      } finally {
        if (data === null) assert.equal(fs.existsSync(packageFile), false)
        else assert.equal(fs.readFileSync(packageFile, 'utf8'), text)
        assert.deepEqual(blocked, [])
      }
    }

    const manifest = {
      dependencies: {
        exact: '1.2.3', caret: '^2.0.0', tilde: '~1.2.3', short: '1', minor: '1.2',
        x: '1.x', patch: '1.2.*', v: 'v1.2.3', gt: '>1.2.3', lte: '<=1.2.3',
        union: '^1.0.0 || ^2.0.0', previewstable: '1.0.0', previewbeta: '3.0.0-beta.1',
        alias: 'npm:@org/data@~1.0.1', '@org/abc': '^1.0.0', duplicate: '^3.0.0', tie: '~1.0.0',
        wild: '*', tag: 'latest', local: 'file:../a', work: 'workspace:*', absent: '1.2.3',
        same: '2.3.4', greater: '3.0.0', covered: '2.x', coveredMinor: '2.3', coveredPatch: '2.3.x'
      },
      devDependencies: { duplicate: '~1.0.0', tie: '^1.0.0', dev: '1.0.0' },
      optionalDependencies: { opt: '1.0.0' },
      peerDependencies: { peer: '1.0.0' },
      packageManager: 'pnpm@1.2.3'
    }
    const expected = {
      exact: '2.3.4', caret: '^2.3.4', tilde: '~2.3.4', short: '2', minor: '2.3',
      x: '2.x', patch: '2.3.*', v: 'v2.3.4', gt: '>=2.3.4', lte: '^2.3.4',
      union: '^2.3.4', previewstable: '2.7.3', previewbeta: '3.0.0-beta.2',
      alias: 'npm:@org/data@~2.3.4', '@org/abc': '^2.3.4', duplicate: '~2.3.4', tie: '^2.3.4',
      dev: '2.3.4', opt: '2.3.4', pnpm: '2.3.4'
    }
    assert.deepEqual(await check(manifest), expected)
    assert.equal(peak, 8)
    for (const key of ['peer', 'wild', 'tag', 'local', 'work', 'alias']) {
      assert.ok(!requests.includes('/project/' + key), key)
    }
    for (const key of ['same', 'greater', 'covered', 'coveredMinor', 'coveredPatch', 'absent']) {
      assert.ok(requests.includes('/project/' + key), key)
    }
    assert.ok(requests.includes('/scope/%40org%2Fdata'))
    assert.ok(requests.includes('/scope/%40org%2Fabc'))
    const missingRequests = requests.filter(url => url === '/project/absent').length

    // Reproduce stale metadata within a single worker, including across project paths.
    current = '4.1.0'
    assert.deepEqual(await check(manifest), expected)
    assert.deepEqual(requests, [])
    assert.deepEqual(await check({ dependencies: { exact: '~2.0.0', fresh: '1.0.0' } }, undefined, 'other'),
      { exact: '~2.3.4', fresh: '4.1.0' })
    assert.deepEqual(requests, ['/other/fresh'])
    const bin = path.join(root, 'bin')
    assert.deepEqual(await check({ dependencies: { exact: '1.0.0', '@org/lib': '1.0.0' } }, bin),
      { exact: '4.1.0', '@org/lib': '4.1.0' })
    assert.deepEqual(requests.sort(), ['/cwd/exact', '/scope/%40org%2Flib'])
    assert.deepEqual(await check({ dependencies: { absent: '1.0.0' } }, bin), {})
    assert.ok(requests.includes('/cwd/absent'))
    assert.deepEqual(await check({}), {})
    await assert.rejects(check(manifest, path.join(root, 'missing')), /No such directory/)
    await assert.rejects(check('{bad'), /Missing or invalid/)
    await assert.rejects(check(null), /ENOENT/)
    console.log(JSON.stringify({ pin, node: process.version, platform: process.platform, arch: process.arch,
      ncu: '18.3.1', peak, missingRequests, staleAcrossProjects: true, passed: true }))
  } finally {
    server.close()
  }
}

if (process.argv[2] === '--isolated') {
  probe(process.argv[3]).catch(error => {
    console.error(error)
    process.exitCode = 1
  })
} else launch()
