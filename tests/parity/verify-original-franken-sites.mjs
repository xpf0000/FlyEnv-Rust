// Replay the pinned renderers and their incremental edits, then request both real site protocols.
import assert from 'node:assert/strict'
import { execFileSync, spawn } from 'node:child_process'
import { once } from 'node:events'
import { appendFile, copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import http from 'node:http'
import https from 'node:https'
import net from 'node:net'
import { createRequire } from 'node:module'
import { runInNewContext } from 'node:vm'
import { join, resolve } from 'node:path'
import { setTimeout as sleep } from 'node:timers/promises'
import { pathToFileURL } from 'node:url'

const [repoPath, caddy, franken, phpFpm] = process.argv.slice(2)
const repo = resolve(repoPath)
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
assert.equal(execFileSync('git', ['-C', repo, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(), pin)
execFileSync('git', ['-C', repo, 'diff', '--quiet', pin, '--', 'src', 'static/tmpl'])
for (const binary of [caddy, franken, phpFpm]) assert.ok(binary?.startsWith('/'))
// Execute the original Vue form's defaults, merge and linked port computations. No application store is opened.
const requireOriginal = createRequire(join(repo, 'package.json'))
const vue = requireOriginal('vue')
const ts = requireOriginal('typescript')
const { merge } = await import(pathToFileURL(requireOriginal.resolve('lodash-es')).href)
const form = await readFile(join(repo, 'src/render/components/Host/Edit.vue'), 'utf8')
function section(start, end) {
  const from = form.indexOf(start), to = form.indexOf(end, from)
  assert.ok(from >= 0 && to > from)
  return form.slice(from, to)
}
const controls = ts.transpileModule(section('  const item = ref<HostEditForm>', '  const appStore =')
  + section('  const portAdvanced =', '  const php = computed(')
  + 'globalThis.form = { item, portAdvanced, onPortTouched, primaryPort, primaryPortSSL };',
  { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText
function originalForm(edit) {
  const context = { ref: vue.ref, computed: vue.computed, reactive: vue.reactive, uuid: () => 'fixture', merge,
    props: { edit, isEdit: !!edit } }
  runInNewContext(controls, context)
  return context.form
}
const fresh = originalForm()
assert.equal(fresh.portAdvanced.value, false)
fresh.primaryPort.value = 18081
assert.equal(fresh.item.value.port.frankenphp, 18081)
fresh.item.value.port.frankenphp = 19081
fresh.onPortTouched('frankenphp'); fresh.primaryPort.value = 18082
assert.equal(fresh.item.value.port.frankenphp, 19081)
const old = originalForm({ port: { caddy: 18081, apache: 18081, nginx: 18081, caddy_ssl: 18443, apache_ssl: 18443, nginx_ssl: 18443 } })
assert.equal(old.portAdvanced.value, true)
assert.equal(old.item.value.port.frankenphp, 80)
assert.equal(old.item.value.port.frankenphp_ssl, 443)
old.primaryPort.value = 18083; old.primaryPortSSL.value = 18444
assert.equal(old.item.value.port.caddy, 18081)
assert.equal(old.item.value.port.frankenphp_ssl, 443)
console.log('Original Edit.vue: untouched ports follow, explicit HTTP override survives, old Caddy port values are shadowed by new FrankenPHP defaults on reopening the form.')
const root = await mkdtemp('/tmp/flyenv-site-bind-')
const children = []
const listeners = []
const upstream = http.createServer((req, res) => res.end(`upstream ${req.url}`))
async function reserve(server) {
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  return server.address().port
}
function close(server) { return new Promise(resolve => server.close(resolve)) }
async function stopChild(child) {
  if (child.exitCode !== null || child.signalCode !== null) return
  const done = once(child, 'exit')
  const force = setTimeout(() => {
    console.warn(`Fixture PID ${child.pid} did not exit on SIGTERM; sending SIGKILL.`)
    child.kill('SIGKILL')
  }, 3000)
  try {
    child.kill('SIGTERM')
    await done
  } finally {
    clearTimeout(force)
  }
}
function get(port, pathname, ca, hostname = 'localhost') {
  return new Promise((resolve, reject) => {
    const client = ca ? https : http
    const req = client.get({ hostname: '127.0.0.1', port, path: pathname, headers: { Host: hostname },
      ...(ca ? { ca, servername: hostname } : {}), timeout: 900, agent: false }, res => {
      let body = ''
      res.setEncoding('utf8'); res.on('data', part => { body += part }); res.on('end', () => resolve([res.statusCode, body]))
      res.on('error', reject)
    })
    req.on('error', reject); req.on('timeout', () => req.destroy(Error('HTTP timeout')))
  })
}
async function waitFor(check) {
  let last
  for (let i = 0; i < 90; i++) {
    try { return await check() } catch (error) { last = error; await sleep(100) }
  }
  throw last
}
try {
  process.env.HOME = root
  const templates = join(root, 'static/tmpl')
  const www = join(root, 'web root')
  for (const dir of [templates, www, join(root, 'vhost/logs')]) await mkdir(dir, { recursive: true })
  for (const name of ['nginx.vhost', 'nginxSSL.vhost', 'apache.vhost', 'apacheSSL.vhost', 'CaddyfileVhost', 'CaddyfileVhostSSL', 'FrankenphpVhost', 'FrankenphpVhostSSL']) {
    await copyFile(join(repo, 'static/tmpl', name.startsWith('Frankenphp') ? '' : 'macOS', name), join(templates, name))
  }
  global.Server = { BaseDir: root, Static: join(root, 'static') }
  const load = file => import(pathToFileURL(join(repo, file)).href)
  const c = await load('src/fork/module/Caddy/Host.ts')
  const f = await load('src/fork/module/FrankenPHP/Host.ts')
  const store = await load('src/fork/module/Host/HostFile.ts')
  const backend = await reserve(upstream)
  const route = [{ path: '/probe*', url: 'http://127.0.0.1:' + backend }]
  const ports = []
  for (let i = 0; i < 4; i++) { const server = net.createServer(); listeners.push(server); ports.push(await reserve(server)) }
  const [ch, cs, fh, fs] = ports
  const site = { id: 701, type: 'php', name: 'localhost', alias: 'another.localhost', root: www,
    useSSL: true, ssl: { cert: '', key: '' }, port: { caddy: ch, caddy_ssl: cs, frankenphp: fh, frankenphp_ssl: fs }, reverseProxy: route }
  await writeFile(join(www, 'index.html'), 'private static')
  await writeFile(join(www, 'sapi.php'), '<?php echo PHP_SAPI;')
  const fpmEnv = { HOME: root, TMPDIR: root, PATH: '/usr/bin:/bin', PHP_INI_SCAN_DIR: root }
  const version = execFileSync(phpFpm, ['-n', '-v'], { env: fpmEnv, encoding: 'utf8' }).match(/PHP (\d+)\.(\d+)\./)
  assert.ok(version)
  const phpNumber = version[1] + version[2]
  const socket = join(root, 'php-' + phpNumber + '.sock')
  const pool = join(root, 'php-fpm.conf')
  await writeFile(pool, `[global]\ndaemonize=no\nerror_log=${root}/fpm.log\n[proof]\nlisten=${socket}\npm=static\npm.max_children=1\n`)
  const fpm = spawn(phpFpm, ['-n', '-F', '-y', pool], { env: fpmEnv, cwd: root, stdio: 'ignore' })
  children.push(fpm)
  const phpSite = { ...site, id: 703, name: 'php.localhost', alias: '', phpVersion: Number(phpNumber), reverseProxy: [] }
  await c.makeCaddyConf(site); await f.makeFrankenPHPConf(site); await c.makeCaddyConf(phpSite)
  const conf = (engine, id = site.id) => join(root, 'vhost', engine, `${id}.conf`)
  const legacy = { ...site, id: 702, name: 'legacy.localhost', port: { caddy: ch, caddy_ssl: cs } }
  await store.saveHostList([legacy])
  await f.fixVHost()
  const repaired = await readFile(conf('frankenphp', legacy.id), 'utf8')
  assert.ok(repaired.includes('http://legacy.localhost:' + ch) && repaired.includes('https://legacy.localhost:' + cs))
  assert.ok(!repaired.includes('reverse_proxy'))
  console.log('Legacy FrankenPHP repair retained both fallback Caddy ports and omitted the saved proxy rule.')
  for (const [engine, bin, update] of [['caddy', caddy, c.updateCaddyConf], ['frankenphp', franken, f.updateFrankenPHPConf]]) {
    const original = await readFile(conf(engine), 'utf8')
    assert.equal(original.match(/reverse_proxy \/probe\*/g)?.length, 2)
    assert.ok(original.includes('tls internal'))
    assert.ok(original.includes(engine === 'caddy' ? '##Static Site Caddy##' : 'php_server'))
    await appendFile(conf(engine), '\n# retained user directive\n')
    await update({ ...site, reverseProxy: [{ path: '/changed*', url: route[0].url }] }, site)
    const edited = await readFile(conf(engine), 'utf8')
    assert.equal(edited.match(/reverse_proxy \/changed\*/g)?.length, 1)
    assert.equal(edited.match(/reverse_proxy \/probe\*/g)?.length ?? 0, 0)
    assert.ok(edited.includes('# retained user directive'))
    console.log(`${engine}: initial proxy in HTTP+HTTPS; after edit updated HTTP, HTTPS lost the proxy; user directive survived.`)
    const folder = join(root, engine)
    await mkdir(folder)
    const env = { HOME: folder, TMPDIR: folder, PATH: '/usr/bin:/bin', XDG_DATA_HOME: folder,
      XDG_CONFIG_HOME: folder, PHP_INI_SCAN_DIR: folder, PHPRC: folder, GOMAXPROCS: '2' }
    const storage = join(folder, 'pki-store')
    const header = `{\n admin off\n skip_install_trust\n auto_https disable_redirects\n storage file_system ${storage}\n servers {\n protocols h1\n }\n${engine === 'frankenphp' ? ' frankenphp {\n num_threads 2\n }\n' : ''}}\n(set-log) {\n log {\n output file {args[0]}\n }\n}\n`
    const path = join(folder, 'Caddyfile')
    const fpmSite = engine === 'caddy' ? await readFile(conf(engine, phpSite.id), 'utf8') : ''
    if (fpmSite) assert.ok(fpmSite.includes('import enable-php-select ' + phpNumber))
    // Retain the upstream FastCGI snippet and redirect only its socket path into this temporary root.
    const mainTemplate = await readFile(join(repo, 'static/tmpl/macOS/Caddyfile'), 'utf8')
    const snippet = mainTemplate.match(/\(enable-php-select\) \{[\s\S]*?\n\}/)[0]
      .replace('/tmp/phpwebstudy-php-cgi-{args[0]}.sock', root + '/php-{args[0]}.sock')
    await writeFile(path, header + (fpmSite ? snippet + '\n' : '') + (original + '\n' + fpmSite).replace(/(https?:\/\/[^\n{}]+ \{\n)/g, '$1 bind 127.0.0.1\n'))
    execFileSync(bin, ['adapt', '--config', path], { cwd: folder, env, stdio: ['ignore', 'pipe', 'pipe'] })
    // Each HTTP/HTTPS pair remains held until starting its own engine.
    for (const i of (engine === 'caddy' ? [0, 1] : [2, 3])) await close(listeners[i])
    const child = spawn(bin, ['run', '--config', path], { cwd: folder, env, stdio: ['ignore', 'ignore', 'pipe'] })
    children.push(child)
    let diagnostic = ''; child.stderr.on('data', data => { diagnostic = (diagnostic + data).slice(-3000) })
    const [plain, tls] = engine === 'caddy' ? [ch, cs] : [fh, fs]
    await waitFor(async () => {
      assert.equal(child.exitCode, null, diagnostic)
      assert.deepEqual(await get(plain, '/index.html'), [200, 'private static'])
      const ca = await readFile(join(storage, 'pki/authorities/local/root.crt'))
      assert.deepEqual(await get(tls, '/index.html', ca), [200, 'private static'])
      for (const [port, trust] of [[plain, undefined], [tls, ca]]) {
        assert.deepEqual(await get(port, '/probe?keep=1', trust), [200, 'upstream /probe?keep=1'])
        if (engine === 'frankenphp') assert.deepEqual(await get(port, '/sapi.php', trust), [200, 'frankenphp'])
        else assert.deepEqual(await get(port, '/sapi.php', trust, 'php.localhost'), [200, 'fpm-fcgi'])
      }
    })
    console.log(`${engine} PID ${child.pid}, HTTP ${plain}, private-CA HTTPS ${tls}, static and two proxy query responses${engine === 'frankenphp' ? ', embedded PHP in the nominally static site' : ', same ports also serve a second name through the private PHP-FPM socket'}.`)
  }
  assert.deepEqual(await get(ch, '/index.html'), [200, 'private static'])
  assert.deepEqual(await get(fh, '/sapi.php'), [200, 'frankenphp'])
  assert.deepEqual(await get(ch, '/sapi.php', undefined, 'php.localhost'), [200, 'fpm-fcgi'])
  console.log('Both engines answered independently and concurrently on four private loopback listeners.')
} finally {
  await Promise.all(children.map(stopChild))
  for (const server of [upstream, ...listeners]) if (server.listening) await close(server)
  await rm(root, { recursive: true, force: true })
}
