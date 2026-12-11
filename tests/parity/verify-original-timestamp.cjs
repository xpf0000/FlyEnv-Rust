// Mount the pinned Timestamp setup with Vue and an isolated clock and clipboard.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const { createRequire } = require('node:module')
const path = require('node:path')
const vm = require('node:vm')

const original = path.resolve(process.argv[2] ?? '../FlyEnv')
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
const filename = 'src/render/components/Tools/Timestamp/Index.vue'
const originalRequire = createRequire(path.join(original, 'package.json'))
const vue = originalRequire('vue')
const { parse, compileScript } = originalRequire('@vue/compiler-sfc')
const { transformSync } = originalRequire('esbuild')
const source = execFileSync('git', ['-C', original, 'show', `${pin}:${filename}`], { encoding: 'utf8' })
const { descriptor, errors } = parse(source, { filename })
assert.deepEqual(errors, [])
const { content } = compileScript(descriptor, { id: 'original-timestamp' })
const { code } = transformSync(content, { loader: 'ts', format: 'cjs', target: 'node22' })

let now = 1499
const intervals = new Map()
const clipboard = []
const messages = []
const modules = {
  vue,
  '@/util/Element': { MessageSuccess: message => messages.push(message) },
  '@lang/index': { I18nT: key => key },
  '@/util/NodeFn': { clipboard: { writeText: text => clipboard.push(text) } },
}
const moduleExports = { exports: {} }
const evaluate = vm.runInNewContext(`(function (require, module, exports) { ${code}\n})`, {
  Date: class extends Date { static now() { return now } },
  window: {
    setInterval(update, period) {
      assert.equal(period, 1000)
      assert.equal(intervals.size, 0)
      intervals.set(1, update)
      return 1
    },
  },
  clearInterval(id) { assert.equal(intervals.delete(id), true) },
})
evaluate(name => modules[name], moduleExports, moduleExports.exports)

const { setup } = moduleExports.exports.default
const renderer = vue.createRenderer({ createComment: () => ({}), insert() {}, remove() {} })
let state
const app = renderer.createApp({ setup(props, context) {
  state = setup(props, context)
  return () => null
} })
app.mount({})
try {
  assert.equal(state.current.value, 1)
  now = 1500
  intervals.get(1)()
  assert.equal(state.current.value, 2)
  state.doCopy(state.current.value)
  assert.deepEqual(clipboard, ['2'])
  assert.deepEqual(messages, ['base.copySuccess'])

  assert.equal(state.datetime0.value, '')
  state.timestamp0.value = '0'
  assert.equal(state.datetime0.value, new Date(0).toLocaleString())
  const instant = 1710054000000
  state.timestamp0.value = `${instant / 1000}seconds`
  assert.equal(state.datetime0.value, new Date(instant).toLocaleString())
  state.flag0.value = 1
  state.timestamp0.value = String(instant)
  assert.equal(state.datetime0.value, new Date(instant).toLocaleString())
  state.timestamp0.value = 'not a number'
  assert.equal(state.datetime0.value, '')
  state.timestamp0.value = '8640000000000001'
  assert.equal(state.datetime0.value, 'Invalid Date')

  assert.equal(state.timestamp1str.value, '')
  state.timestamp1.value = '-1'
  assert.equal(state.timestamp1str.value, '-1')
  state.timestamp1.value = '1999'
  assert.equal(state.timestamp1str.value, '1')
  state.flag1.value = 1
  assert.equal(state.timestamp1str.value, '1999')
  state.timestamp1.value = null
  assert.equal(state.timestamp1str.value, '')
} finally {
  app.unmount()
}
assert.equal(intervals.size, 0)
console.log(`Original timestamp conversion and timer lifecycle passed in ${Intl.DateTimeFormat().resolvedOptions().timeZone}.`)
