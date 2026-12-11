import assert from 'node:assert/strict'
import { execFileSync, spawn, spawnSync } from 'node:child_process'
import { once } from 'node:events'
import { access, appendFile, copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { get as httpGet } from 'node:http'
import { get as httpsGet } from 'node:https'
import net from 'node:net'
import { dirname, join, resolve } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { pathToFileURL } from 'node:url'

const [repoArgument, nginx, openssl, ...webBins] = process.argv.slice(2)
const frankenArgument = webBins.indexOf('--frankenphp')
const caddyBins = frankenArgument < 0 ? webBins : webBins.slice(0, frankenArgument)
const frankenBins = frankenArgument < 0 ? [] : webBins.slice(frankenArgument + 1)
assert(repoArgument && nginx && openssl, 'Expected the pinned original checkout, nginx and openssl')
assert.equal(process.platform, 'darwin')
const repo = resolve(repoArgument)
const revision = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
assert.equal(
  execFileSync('git', ['rev-parse', 'HEAD'], {
    cwd: repo,
    encoding: 'utf8',
  }).trim(),
  revision,
)
execFileSync('git', ['diff', '--quiet', revision, '--', 'src', 'static/tmpl'], {
  cwd: repo,
})
const root = await mkdtemp('/tmp/flyenv-site-proof-')
let child
const load = (path) => import(pathToFileURL(join(repo, path)).href)
const urlFor = (name, tls) => ({
  hostname: '127.0.0.1',
  path: '/',
  headers: { Host: name },
  agent: false,
  ...(tls ? { servername: name } : {}),
})

async function portSet(count) {
  const servers = []
  try {
    for (let i = 0; i < count; i++) {
      const server = net.createServer()
      servers.push(server)
      server.listen(0, '127.0.0.1')
      await once(server, 'listening')
    }
    return servers.map((server) => server.address().port)
  } finally {
    await Promise.all(servers.map((server) => new Promise((done) => server.close(done))))
  }
}

async function body(name, port, ca, path = '/') {
  return new Promise((done, fail) => {
    const request = (ca ? httpsGet : httpGet)(
      { ...urlFor(name, !!ca), path, port, ca, timeout: 900 },
      (response) => {
        let text = ''
        response.setEncoding('utf8')
        response.on('data', (part) => {
          text += part
        })
        response.on('end', () => done([response.statusCode, text]))
        response.on('error', fail)
      },
    )
    request.on('error', fail)
    request.on('timeout', () => request.destroy(new Error('HTTP timeout')))
  })
}

async function expectContent(name, port, value, ca, path) {
  let last
  for (let i = 0; i < 65; i++) {
    try {
      last = await body(name, port, ca, path)
      if (last[0] === 200 && last[1] === value) return
    } catch (err) {
      last = String(err)
    }
    await delay(90)
  }
  throw new Error('Unexpected response for ' + name + ': ' + JSON.stringify(last))
}

try {
  process.env.HOME = root
  const tmpl = join(root, 'static/tmpl')
  const runtime = join(root, 'runtime')
  for (const dir of [tmpl, runtime, join(root, 'logs')]) await mkdir(dir, { recursive: true })
  for (const name of [
    'nginx.vhost',
    'nginxSSL.vhost',
    'apache.vhost',
    'apacheSSL.vhost',
    'CaddyfileVhost',
    'CaddyfileVhostSSL',
    'FrankenphpVhost',
    'FrankenphpVhostSSL',
  ]) {
    const folder = name.startsWith('Frankenphp') ? 'static/tmpl' : 'static/tmpl/macOS'
    await copyFile(join(repo, folder, name), join(tmpl, name))
  }
  global.Server = { BaseDir: root, Static: dirname(tmpl) }
  const { makeNginxConf, updateNginxConf, delVhost } = await load('src/fork/module/Nginx/Host.ts')
  const apache = await load('src/fork/module/Apache/Host.ts')
  const { saveHostList, fetchHostList } = await load('src/fork/module/Host/HostFile.ts')
  const [first, second, tls] = await portSet(3)
  const cert = join(root, 'cert.pem')
  const key = join(root, 'key.pem')
  execFileSync(
    openssl,
    [
      'req',
      '-x509',
      '-newkey',
      'rsa:2048',
      '-nodes',
      '-days',
      '1',
      '-subj',
      '/CN=localhost',
      '-addext',
      'subjectAltName=DNS:localhost,DNS:renamed.localhost,DNS:alias.localhost',
      '-out',
      cert,
      '-keyout',
      key,
    ],
    { stdio: 'ignore' },
  )
  const ca = await readFile(cert)
  const makeSite = (id, value, port, useSSL) => ({
    id,
    type: 'php',
    name: 'localhost',
    alias: '',
    root: join(root, value + ' project'),
    port: { nginx: port, nginx_ssl: tls, apache: port, apache_ssl: tls },
    useSSL,
    autoSSL: false,
    ssl: { cert, key },
    nginx: { rewrite: '' },
  })
  const a = makeSite('siteA', 'alpha', first, true)
  const b = makeSite('siteB', 'beta', second, false)
  for (const [site, value] of [
    [a, 'alpha'],
    [b, 'beta'],
  ]) {
    await mkdir(site.root)
    await writeFile(join(site.root, 'index.html'), value)
    await makeNginxConf(site)
  }
  const apacheFile = site => join(root, 'vhost/apache', site.id + '.conf')
  const phpSite = { ...a, phpVersion: 84 }
  await apache.makeApacheConf(phpSite)
  await apache.makeApacheConf(b)
  const apacheText = await readFile(apacheFile(phpSite), 'utf8')
  for (const value of [a.id + '-error_log', 'VirtualHost *:' + first,
    'VirtualHost *:' + tls, cert, key, 'phpwebstudy-php-cgi-84.sock']) assert.ok(apacheText.includes(value))
  assert.ok((await readFile(apacheFile(b), 'utf8')).includes('##Static Site Apache##'))
  await appendFile(apacheFile(a), '\n# private Apache custom marker\n')
  const renamedApache = { ...phpSite, name: 'renamed.localhost', alias: 'alias.localhost', root: b.root }
  await apache.updateApacheConf(renamedApache, phpSite)
  const updatedApache = await readFile(apacheFile(renamedApache), 'utf8')
  for (const value of ['private Apache custom marker', 'ServerName renamed.localhost', 'alias.localhost',
    'DocumentRoot "' + b.root + '"', 'phpwebstudy-php-cgi-84.sock']) assert.ok(updatedApache.includes(value), value)
  const apacheLog = (site, kind) => join(root, 'vhost/logs', site.id + '-' + kind + '_log')
  for (const site of [a, b])
    for (const kind of ['access', 'error']) await writeFile(apacheLog(site, kind), site.id)
  await apache.delVhost(renamedApache)
  for (const kind of ['access', 'error']) {
    await assert.rejects(access(apacheLog(a, kind)), { code: 'ENOENT' })
    assert.equal(await readFile(apacheLog(b, kind), 'utf8'), b.id)
  }
  await assert.rejects(access(apacheFile(a)), {code:'ENOENT'})
  await access(apacheFile(b))
  console.log('Original Apache generated both named ports, PHP socket and static site, preserved a custom directive, and removed only the renamed ID')
  if (caddyBins.length || frankenBins.length) {
    const { verifyCaddySites } = await import('./original-caddy-sites.mjs')
    await verifyCaddySites({ root, load, portSet, expectContent, ca, a, b, caddyBins, frankenBins })
  }
  const generated = (site) => join(root, 'vhost/nginx', site.id + '.conf')
  const rewrite = (site) => join(root, 'vhost/rewrite', site.id + '.conf')
  const config = join(root, 'nginx.conf')
  await writeFile(
    config,
    'daemon off; master_process on; worker_processes 1; pid "' +
      root +
      '/nginx.pid"; error_log "' +
      root +
      '/logs/error.log"; events {} http { include "' +
      runtime +
      '/*.conf"; }',
  )
  async function publish(site) {
    // The stock file listens on all interfaces. Limit only the private probe listener.
    const content = await readFile(generated(site), 'utf8')
    await writeFile(
      join(runtime, site.id + '.conf'),
      content.replace(/^(\s*listen\s+)(\d+)/gm, (_, start, port) => start + '127.0.0.1:' + port),
    )
  }
  const args = ['-p', root + '/', '-c', config]
  const validate = () => execFileSync(nginx, [...args, '-t'], { stdio: 'pipe' })
  await publish(a)
  await publish(b)
  validate()
  child = spawn(nginx, args, { stdio: 'ignore' })
  await expectContent('localhost', first, 'alpha')
  await expectContent('localhost', tls, 'alpha', ca)
  await expectContent('localhost', second, 'beta')
  const edited = {
    ...a,
    name: 'renamed.localhost',
    alias: 'alias.localhost',
    root: b.root,
    nginx: { rewrite: '# per-site rewrite' },
  }
  await appendFile(generated(a), '\n# custom vhost directive marker\n')
  await updateNginxConf(edited, a)
  const text = await readFile(generated(edited), 'utf8')
  assert.match(text, /custom vhost directive marker/)
  assert.match(text, /server_name alias\.localhost renamed\.localhost;/)
  assert.equal(await readFile(rewrite(edited), 'utf8'), '# per-site rewrite')
  await saveHostList([edited, b])
  assert.deepEqual(await fetchHostList(), [edited, b])
  await publish(edited)
  validate()
  child.kill('SIGHUP')
  await expectContent('renamed.localhost', first, 'beta')
  await expectContent('alias.localhost', tls, 'beta', ca)
  await delVhost(edited)
  for (const file of [generated(edited), rewrite(edited)])
    await assert.rejects(access(file), { code: 'ENOENT' })
  for (const file of [
    generated(b),
    rewrite(b),
    cert,
    key,
    join(a.root, 'index.html'),
    join(b.root, 'index.html'),
  ])
    await access(file)
  await rm(join(runtime, a.id + '.conf'))
  await saveHostList([b])
  validate()
  child.kill('SIGHUP')
  await expectContent('localhost', second, 'beta')
  assert.deepEqual(await fetchHostList(), [b])
  let closed = false
  for (let count = 0; count < 50 && !closed; count++) {
    try {
      await body('renamed.localhost', first)
    } catch (err) {
      closed = err.code === 'ECONNREFUSED'
    }
    if (!closed) await delay(100)
  }
  assert(closed, 'deleted listener remained open after reload')

  const occupied = net.createServer((socket) => socket.end())
  occupied.listen(0, '127.0.0.1')
  await once(occupied, 'listening')
  try {
    const blocked = join(root, 'occupied.conf')
    const log = join(root, 'logs/occupied.log')
    await writeFile(
      blocked,
      'daemon off; pid "' +
        root +
        '/occupied.pid"; error_log "' +
        log +
        '"; events {} http { server { listen 127.0.0.1:' +
        occupied.address().port +
        '; } }',
    )
    const args = ['-p', root + '/', '-c', blocked]
    execFileSync(nginx, [...args, '-t'], { stdio: 'pipe' })
    const result = spawnSync(nginx, args, { timeout: 8000 })
    assert.ifError(result.error)
    assert.equal(result.status, 1)
    assert.match(await readFile(log, 'utf8'), /bind\(\).*failed/)
    assert(occupied.listening)
  } finally {
    await new Promise((done) => occupied.close(done))
  }
  // Exercise the original reducer's conflict path without allowing an unexpected
  // acceptance to call a privileged generator or traverse a document root.
  const { Host } = await load('src/fork/module/Host/index.ts')
  const hostOwner = new Host()
  hostOwner._addVhost = async () => {
    throw new Error('unexpectedly reached generator')
  }
  const previous = {
    ...b,
    port: { nginx: second, apache: second, caddy: second, frankenphp: second },
  }
  await saveHostList([previous])
  let conflict
  try {
    await hostOwner.handleHost({ ...previous, id: 'anotherId' }, 'add')
  } catch (error) {
    conflict = String(error)
  }
  assert(
    conflict && !conflict.includes('unexpectedly reached generator'),
    'duplicate did not fail before mutation',
  )
  assert.deepEqual(await fetchHostList(), [previous])
  await hostOwner._initHost([{ ...previous, alias: 'a.localhost\n127.0.0.1\n::1' }], false, true)
  assert.equal(await readFile(join(root, 'app.hosts.txt'), 'utf8'), '')
  // Characterize the upstream legacy-name fallback when a name matches a different ID.
  const legacyCollision = { ...b, id: edited.name }
  await makeNginxConf(legacyCollision)
  await delVhost(edited)
  await assert.rejects(access(generated(legacyCollision)), { code: 'ENOENT' })
  await access(generated(b))
  console.log(
    'PASS original backend refusal, private hosts preview and legacy-name collision characterization',
  )
  console.log(
    'PASS original Nginx documents, HTTP/TLS, same-name ports, ID-stable edit, preserved custom directive, shared document root and scoped deletion',
  )
} finally {
  if (child && child.exitCode === null && child.signalCode === null) {
    const exit = once(child, 'exit')
    child.kill('SIGQUIT')
    const force = setTimeout(() => child.kill('SIGKILL'), 3000)
    try {
      await exit
    } finally {
      clearTimeout(force)
    }
  }
  await rm(root, { recursive: true, force: true })
}
