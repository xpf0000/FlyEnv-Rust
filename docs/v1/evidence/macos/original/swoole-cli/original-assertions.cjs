'use strict'

const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const { createRequire } = require('node:module')
const { resolve, join } = require('node:path')

const original = resolve(process.argv[2] ?? '../FlyEnv')
const revision = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
const requireOriginal = createRequire(join(original, 'package.json'))
const ts = requireOriginal('typescript')

function readSource(file) {
  return execFileSync('git', ['-C', original, 'show', revision + ':' + file], {
    encoding: 'utf8'
  })
}

function loadProjectHelper() {
  const source = readSource('src/render/components/SwooleCli/project.ts')
  const sourceWithResolvedAlias = source.replace("'@/util/path-browserify'", "'pathe'")
  const { outputText } = ts.transpileModule(sourceWithResolvedAlias, {
    compilerOptions: { module: ts.ModuleKind.CommonJS }
  })
  const exports = {}
  new Function('require', 'exports', outputText)(requireOriginal, exports)
  return exports
}

function loadOutputParser() {
  const source = readSource('src/fork/module/SwooleCli/index.ts')
  const start = source.indexOf('const parse = (str:')
  const stop = source.indexOf('let lastError:', start)
  if (start === -1 || stop === -1) throw new Error('Could not locate original Swoole CLI output parser')
  const declaration = source.slice(start, stop).replace('(str: string)', '(str)')
  return new Function(declaration + '\nreturn parse')()
}

const helpers = loadProjectHelper()
const command = helpers.swooleCliPresetCommand
const project = '/tmp/项目 root'

assert.equal(command('native', project, 38400), 'swoole-cli server.php 38400')
assert.equal(command('native', project, 0), 'swoole-cli server.php 3000')
assert.equal(command('hyperf', project, 38400), 'swoole-cli bin/hyperf.php start')
assert.equal(command('easyswoole', project, 38400), 'swoole-cli easyswoole server start')
assert.equal(
  command('laravel-octane', project, 38400),
  'swoole-cli artisan octane:start --server=swoole --host=127.0.0.1 --port=38400'
)
assert.equal(command('php-script', project, 38400, project + '/入口 $x.php'), 'swoole-cli "入口 \\$x.php"')
assert.equal(command('custom', project, 38400), '')
assert.equal(helpers.projectRelativePath(project, project + '2/a.php'), project + '2/a.php')
assert.equal(helpers.inferSwooleCliPreset({ runCommand: 'swoole-cli bin/hyperf.php start' }), 'hyperf')
assert.equal(
  helpers.inferSwooleCliPreset({
    swooleCliPreset: 'custom',
    runCommand: 'swoole-cli bin/hyperf.php start'
  }),
  'custom'
)

const parse = loadOutputParser()
assert.deepEqual(parse('swoole\r\nVersion => v6.0.2\r\nPHP 8.4.1'), { version: '6.0.2', php: '8.4.1' })
assert.deepEqual(parse('Swoole-CLI version v5.2.1'), { version: '5.2.1', php: undefined })
assert.deepEqual(parse('PHP 8.4.8 (cli)'), { version: undefined, php: '8.4.8' })
assert.deepEqual(parse('command output unknown'), { version: undefined, php: undefined })

console.log('Original FlyEnv commit ' + revision)
console.log('14 assertions passed against original Swoole CLI project helpers and output parser')
