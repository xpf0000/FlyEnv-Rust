// Execute the original generators directly. Only temporary files are touched.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { appendFile, copyFile, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const [checkout, output] = process.argv.slice(2)
assert(checkout && output, 'Expected original checkout and output path')
const repo = resolve(checkout)
const revision = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
const git = (...args) => execFileSync('git', args, { cwd: repo, encoding: 'utf8' }).trim()
assert.equal(git('rev-parse', 'HEAD'), revision)
git('diff', '--quiet', revision, '--', 'src', 'static/tmpl')
assert.equal(process.platform, 'darwin')
const root = await mkdtemp('/tmp/flyenv-original-vhost-')
const engines = ['Nginx', 'Apache', 'Caddy', 'FrankenPHP']
const result = { revision, templates: {} }
try {
  process.env.HOME = root
  const tmpl = join(root, 'static/tmpl')
  await mkdir(tmpl, { recursive: true })
  global.Server = { BaseDir: root, Static: join(root, 'static'), NginxDir: join(root, 'nginx') }
  const conf = (key, id) => join(root, 'vhost', key, id + '.conf')
  const sources = {}
  for (const engine of engines) {
    const key = engine.toLowerCase()
    for (const suffix of ['', 'SSL']) {
      const file = { Caddy: 'CaddyfileVhost', FrankenPHP: 'FrankenphpVhost' }[engine]
      const name = file ? file + suffix : key + suffix + '.vhost'
      const dir = engine === 'FrankenPHP' ? 'static/tmpl' : 'static/tmpl/macOS'
      await copyFile(join(repo, dir, name), join(tmpl, name))
      result.templates[key + suffix] = await readFile(join(tmpl, name), 'utf8')
    }
    const src = join(repo, 'src/fork/module', engine, 'Host.ts')
    sources[engine] = await import(pathToFileURL(src).href)
  }
  await copyFile(join(repo, 'static/tmpl/macOS/enable-php.conf'), join(tmpl, 'enable-php.conf'))
  const simple = {
    id: 'row82', type: 'php', name: 'demo.test', alias: 'z.test\na.test\nz.test',
    root: join(root, 'demo project'), autoSSL: false, useSSL: false,
    port: { nginx: 18080, nginx_ssl: 18443, apache: 28080, apache_ssl: 28443,
      caddy: 80, caddy_ssl: 443, frankenphp: 48080, frankenphp_ssl: 48443 },
    ssl: { cert: '', key: '' }, nginx: { rewrite: '' }, reverseProxy: [],
  }
  const ssl = { cert: join(root, 'ssl/cert.pem'), key: join(root, 'ssl/key.pem') }
  const secure = { ...simple, useSSL: true, phpVersion: 84, ssl,
    reverseProxy: [{ path: '/api', url: 'http://127.0.0.1:18881' }] }
  const changed = { ...secure, name: 'new.test', alias: 'www.new.test', phpVersion: 83,
    root: join(root, 'moved'), port: { ...secure.port, nginx: 18081, apache: 28081,
      caddy: 38081, frankenphp: 48081 } }
  const inherited = { ...simple, useSSL: true,
    port: { ...simple.port, frankenphp: undefined, frankenphp_ssl: undefined } }
  for (const [scenario, row] of Object.entries({ simple, secure, changed, inherited })) {
    const files = {}
    for (const engine of engines) {
      const key = engine.toLowerCase()
      const path = conf(key, row.id)
      if (scenario === 'changed') {
        await appendFile(path, '\n# keep this custom line\n')
        await sources[engine]['update' + engine + 'Conf'](row, secure)
      } else {
        await sources[engine]['make' + engine + 'Conf'](row)
      }
      const text = await readFile(path, 'utf8')
      assert(text.includes(row.name) && text.includes(row.root), engine + ' ' + scenario)
      if (scenario === 'changed') assert(text.includes('# keep this custom line'))
      files[key] = text
    }
    result[scenario] = { row, files }
  }
  assert(result.secure.files.frankenphp.includes('https://a.test:48443'))
  assert(result.inherited.files.frankenphp.includes('https://a.test:443'))
  assert(result.secure.files.apache.includes('phpwebstudy-php-cgi-84.sock'))
  assert(result.simple.files.nginx.includes('##Static Site Nginx##'))
  await writeFile(output, JSON.stringify(result, null, 2).replaceAll(root, '/ORIGINAL'))
  console.log('Original 8 templates, 12 generated documents and 4 incremental edits verified')
} finally {
  await rm(root, { recursive: true, force: true })
}
