// Run from the repository root. Load A6 sources even after A7 has advanced.
const vm = require('node:vm')
const { execFileSync } = require('node:child_process')
const ts = require(require.resolve('typescript', { paths: [process.cwd(), '../FlyEnv'] }))
function load(file, imports) {
  const source = execFileSync('git', ['show', '6c97109:' + file], { encoding: 'utf8' })
  const code = ts.transpileModule(source, {compilerOptions: {module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2020}}).outputText
  const exports = {}
  vm.runInNewContext(code, {exports, require(name) {
    if (!(name in imports)) throw Error('missing test dependency ' + name)
    return imports[name]
  }, setInterval(fn) { clock = fn }, clearInterval() {} })
  return exports
}
let clock
function signal(value) {
  const get = () => value
  get.set = next => { value = next }
  get.update = fn => get.set(fn(value))
  return get
}
const nsh = {signal, effect: fn => fn(), cleanup() {}}
const {TerminalSessions} = load('src/components/Terminal/Sessions.ts', {
  nsh, './Provider': {shellTerminal: () => ({key: 'shell'})}
})
const {bootstrap} = load('src/app/Bootstrap.ts', {
  nsh, '../bridge': {request: async () => ({})}, '../store/Preferences': {applySettings() {}},
  '../core/Notification': {fail: e => { throw e }}
})
let initialize = 0, tick = 0
const modules = Array.from({length:64}, () => ({initialize() { initialize++ }, tick() { tick++ }}))
const sessions = new TerminalSessions(() => {})
bootstrap({all: () => modules}, sessions)
clock()
sessions.opened({key:'same', module:'first'}, 31)
sessions.opened({key:'same', module:'second'}, 47)
console.log(JSON.stringify({registered:modules.length, initialize, firstClockTicks:tick,
  openedIds:[31,47], retainedIds:sessions.known().map(s=>s.id)}))
