import assert from 'node:assert/strict'
import { execFileSync, spawn } from 'node:child_process'
import { once } from 'node:events'
import { access, appendFile, mkdir, readFile, writeFile } from 'node:fs/promises'
import { createServer } from 'node:http'
import { join } from 'node:path'

const listen = server => new Promise((resolve, reject) => {
  server.once('error', reject)
  server.listen(0, '127.0.0.1', () => resolve(server.address().port))
})

export async function verifyCaddySites({ root, load, portSet, expectContent, ca, a, b, caddyBins, frankenBins }) {
  const original = await load('src/fork/module/Caddy/Host.ts')
  const frankenphp = await load('src/fork/module/FrankenPHP/Host.ts')
  const [http1, http2, https, frankenHTTP, frankenHTTPS] = await portSet(5)
  const upstream = createServer((request, response) => response.end('upstream ' + request.url))
  const upstreamPort = await listen(upstream)
  try {
    const proxy = [{ path: '/backend*', url: 'http://127.0.0.1:' + upstreamPort }]
    const first = { ...a, alias: 'alias.localhost', port: {
      ...a.port, caddy: http1, caddy_ssl: https, frankenphp: frankenHTTP, frankenphp_ssl: frankenHTTPS,
    }, reverseProxy: proxy }
    const second = { ...b, port: { ...b.port, caddy: http2 } }
    const vhost = (site, engine = 'caddy') => join(root, 'vhost', engine, site.id + '.conf')
    const log = (site, engine = 'caddy') => join(root, 'vhost/logs', site.id + '.' + engine + '.log')
    const text = site => readFile(vhost(site), 'utf8')
    await mkdir(join(root, 'vhost/logs'), { recursive: true })
    await original.makeCaddyConf(first)
    await original.makeCaddyConf(second)
    await frankenphp.makeFrankenPHPConf(first)
    await frankenphp.makeFrankenPHPConf(second)
    assert.ok((await text(first)).includes('http://alias.localhost:' + http1))
    assert.ok((await text(first)).includes('https://localhost:' + https))
    assert.ok((await text(first)).includes('##Static Site Caddy##'))
    assert.ok((await text(first)).includes('reverse_proxy /backend*'))
    assert.ok((await text(second)).includes('http://localhost:' + http2))
    assert.ok((await readFile(vhost(first, 'frankenphp'), 'utf8')).includes('http://localhost:' + frankenHTTP))
    assert.ok((await readFile(vhost(first, 'frankenphp'), 'utf8')).includes('https://alias.localhost:' + frankenHTTPS))
    assert.ok((await readFile(vhost(second, 'frankenphp'), 'utf8')).includes('http://localhost:' + http2))

    const config = join(root, 'Caddy.host.Caddyfile')
    const header = [
      '{', '  admin off', '  auto_https off', '  skip_install_trust',
      '  servers {', '    protocols h1 h2', '  }', '}',
      '(set-log) {', '  log {', '    output file "{args[0]}"', '  }', '}',
      '',
    ].join('\n')
    const local = content => content.replace(/^(https?:\/\/[^\n]+\{)$/gm,'$1\n    bind 127.0.0.1')
    const env = { HOME: root, XDG_CONFIG_HOME: root, XDG_DATA_HOME: root, PATH: '/usr/bin:/bin' }
    async function run(bin, contents, verify) {
      await writeFile(config, contents)
      const args = ['--adapter', 'caddyfile', '--config', config]
      execFileSync(bin, ['validate', ...args], { cwd: root, env, stdio: 'pipe' })
      const child = spawn(bin, ['run', ...args], { cwd: root, env, stdio: 'ignore' })
      try {
        await verify()
      } finally {
        if (child.exitCode === null && child.signalCode === null) {
          const stopped = once(child, 'exit')
          child.kill('SIGTERM')
          await stopped
        }
      }
    }
    for (const bin of caddyBins) {
      const version = execFileSync(bin, ['version'], { env, encoding: 'utf8' }).trim()
      await run(bin, header + '\n' + local(await text(first)) + '\n' + local(await text(second)), async () => {
        await expectContent('localhost', http1, 'alpha')
        await expectContent('alias.localhost', https, 'alpha', ca)
        await expectContent('localhost', http2, 'beta')
        await expectContent('localhost', http1, 'upstream /backend?keep=1', undefined, '/backend?keep=1')
        assert.ok((await readFile(log(first), 'utf8')).includes('alias.localhost'))
        assert.ok((await readFile(log(second), 'utf8')).includes('localhost'))
      })
      console.log('Original Caddy site files answered HTTP, validated TLS and individual logs on ' + version)
    }
    if (frankenBins.length) {
      const phpHeader = header.replace('  servers {', '  frankenphp {\n    num_threads 2\n  }\n  servers {')
      const source = "<?php echo PHP_SAPI . ' ' . PHP_VERSION . ' ' . basename(__DIR__);"
      await writeFile(join(first.root, 'sapi.php'), source)
      await writeFile(join(second.root, 'sapi.php'), source)
      const configurations = await Promise.all([first, second].map(site => readFile(vhost(site, 'frankenphp'), 'utf8')))
      for (const bin of frankenBins) {
        const version = execFileSync(bin, ['version'], { env, encoding: 'utf8' }).trim()
        const php = / PHP (\S+) Caddy /.exec(version)?.[1]
        assert.ok(php, version)
        await run(bin, phpHeader + '\n' + configurations.map(local).join('\n'), async () => {
          await expectContent('localhost', frankenHTTP, 'frankenphp ' + php + ' alpha project', undefined, '/sapi.php')
          await expectContent('alias.localhost', frankenHTTPS, 'frankenphp ' + php + ' alpha project', ca, '/sapi.php')
          await expectContent('localhost', http2, 'frankenphp ' + php + ' beta project', undefined, '/sapi.php')
          await expectContent('localhost', frankenHTTP, 'upstream /backend?keep=1', undefined, '/backend?keep=1')
          assert.ok((await readFile(log(first, 'frankenphp'), 'utf8')).includes('alias.localhost'))
          assert.ok((await readFile(log(second, 'frankenphp'), 'utf8')).includes('localhost'))
        })
        console.log('Original FrankenPHP site files answered embedded PHP, TLS and legacy fallback on ' + version)
      }
    }
    const edited = { ...first, name: 'renamed.localhost', root: second.root, reverseProxy: [] }
    await appendFile(vhost(first), '\n# independently added directive marker\n')
    await original.updateCaddyConf(edited, first)
    const updated = await text(edited)
    assert.ok(updated.includes('https://renamed.localhost:' + https))
    assert.ok(updated.includes(second.root))
    assert.ok(updated.includes('# independently added directive marker'))
    assert.ok(!updated.includes('reverse_proxy /backend*'))
    await original.delVhost(edited)
    for (const file of caddyBins.length ? [vhost(first), log(first)] : [vhost(first)]) {
      await assert.rejects(access(file), { code: 'ENOENT' })
    }
    await access(vhost(second))
    if (caddyBins.length) await access(log(second))
    console.log('Pinned Caddy and FrankenPHP used stable IDs, separate ports and legacy Caddy port fallback')
  } finally {
    await new Promise(resolve => upstream.close(resolve))
  }
}
