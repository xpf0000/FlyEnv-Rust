// Execute the pinned JSON tool store and parser modules in an isolated Chromium renderer.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const fs = require('node:fs/promises')
const { createRequire } = require('node:module')
const path = require('node:path')
const { app, BrowserWindow } = require('electron')

const original = path.resolve(process.env.FLYENV_ORIGINAL_REPO ?? '../FlyEnv')
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
const store = 'src/render/components/Tools/Json/store.ts'
const inputs = [store, 'src/render/util/transform', 'src/render/util/JsonSort.ts',
  'src/render/util/FormatCode.ts', 'src/shared/toml.ts']
const originalRequire = createRequire(path.join(original, 'package.json'))
const { build } = originalRequire('esbuild')

app.on('window-all-closed', () => {})

async function main() {
  assert.equal(execFileSync('git', ['-C', original, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(), pin)
  execFileSync('git', ['-C', original, 'diff', '--quiet', pin, '--', ...inputs])
  const temp = process.env.FLYENV_JSON_PROBE_HOME
  assert.ok(temp && path.basename(temp).startsWith('flyenv-original-json-'))
  assert.equal((await fs.stat(temp)).mode & 0o077, 0)
  let win
  try {
    app.setPath('userData', temp)
    app.setPath('sessionData', temp)
    await app.whenReady()
    const bundle = await build({
      stdin: {
        contents: 'import { JSONStoreTab } from "./' + store + '"; globalThis.JsonToolTab = JSONStoreTab',
        resolveDir: original,
      },
      bundle: true,
      write: false,
      platform: 'browser',
      logLevel: 'silent',
      plugins: [{
        name: 'isolate-tool-ports',
        setup(builder) {
          builder.onResolve({ filter: /^@\/util\/(transform|JsonSort|FormatCode)$/ }, args => ({
            path: path.join(original, 'src/render', args.path.slice(2)) + (args.path.endsWith('transform') ? '/index.ts' : '.ts'),
          }))
          builder.onResolve({ filter: /^(monaco-editor\/esm\/vs\/editor\/editor\.api\.js|@lang\/index|@\/util\/NodeFn)$/ }, args => ({
            path: args.path, namespace: 'probe',
          }))
          builder.onResolve({ filter: /^\.\/json_typegen_wasm_bg\.wasm$/ }, args => ({
            path: path.join(args.resolveDir, args.path), namespace: 'original-wasm',
          }))
          builder.onLoad({ filter: /.*/, namespace: 'original-wasm' }, async args => {
            const bytes = await fs.readFile(args.path)
            const module = new WebAssembly.Module(bytes)
            assert.deepEqual(WebAssembly.Module.imports(module), [])
            const names = WebAssembly.Module.exports(module).map(entry => entry.name)
            assert.ok(names.every(name => /^[$A-Z_a-z][$\w]*$/.test(name)))
            return {
              contents: `const bytes = Uint8Array.from(atob('${bytes.toString('base64')}'), byte => byte.charCodeAt(0));
                         export const { ${names.join(', ')} } = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;`,
            }
          })
          builder.onLoad({ filter: /.*/, namespace: 'probe' }, args => ({
            resolveDir: original,
            contents: {
              'monaco-editor/esm/vs/editor/editor.api.js': 'export const editor = { setModelLanguage(model, language) { model.language = language } }',
              '@lang/index': 'export const I18nT = key => key',
              '@/util/NodeFn': 'import { parseToml, stringifyToml } from "./src/shared/toml.ts"; export const toml = { parse: parseToml, stringify: stringifyToml }',
            }[args.path],
          }))
        },
      }],
    })
    win = new BrowserWindow({ show: false, webPreferences: { sandbox: true, contextIsolation: true } })
    const page = path.join(temp, 'fixture.html')
    await fs.writeFile(page, '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'; script-src \'wasm-unsafe-eval\'"><title>FlyEnv original JSON fixture</title>')
    await win.loadFile(page)
    await win.webContents.executeJavaScript(bundle.outputFiles[0].text)
    const results = await win.webContents.executeJavaScript(`(async () => {
      const tab = new JsonToolTab()
      const model = {}
      let output
      tab.editor = () => ({ setValue(value) { output = value }, getModel() { return model } })
      const probe = async (value, format = 'json', sort) => {
        output = undefined
        tab.value = value
        tab.to = format
        await tab.checkFrom()
        if (sort) tab.transformTo(sort)
        for (let i = 0; output === undefined && i < 20; i++) await new Promise(resolve => setTimeout(resolve, 5))
        return { type: tab.type, output, language: model.language }
      }
      const schema = JSON.stringify({id: 7, name: '雪', active: true, nested: {ready: true}, items: [{key: 'a', score: 1.5}]})
      return {
        sorted: await probe("{z: '雪', /* note */ a: [{c: 3, b: 2}, 1],}", 'json', 'asc'),
        minified: await probe('{"z": 2, "a": true}', 'json-minify'),
        javascript: await probe('{"title": "雪"}', 'js'),
        yaml: await probe('name: 雪\\nflags:\\n  - true\\n  - false'),
        toml: await probe('[server]\\nport = "4321"'),
        tomlInteger: await probe('[server]\\nport = 4321').then(value => value, error => error.message),
        plist: await probe('<plist version="1.0"><dict><key>title</key><string>雪</string></dict></plist>'),
        xml: await probe('<site id="local"><name>雪</name></site>'),
        php: await probe("['name' => 'test', 'count' => 3];"),
        empty: await probe(' '),
        zero: await probe('0'),
        false: await probe('false'),
        url: await probe('https://example.test/group?tag=a&tag=b&empty='),
        typescript: await probe(schema, 'ts'),
        go: await probe(schema, 'goStruct'),
        bson: await probe(schema, 'goBson'),
        java: await probe(schema, 'Java'),
        kotlin: await probe(schema, 'Kotlin'),
        rust: await probe(schema, 'rustSerde'),
        mysql: await probe(schema, 'MySQL'),
        jsdoc: await probe(schema, 'JSDoc'),
      }
    })()`)

    assert.ok(results.sorted.output.includes('\n    "a": ['))
    assert.ok(results.sorted.output.indexOf('"b"') < results.sorted.output.indexOf('"c"'))
    assert.ok(results.sorted.output.indexOf('"a"') < results.sorted.output.indexOf('"z"'))
    assert.deepEqual(results.minified, { type: 'JSON', output: '{"z":2,"a":true}', language: 'json' })
    assert.equal(results.javascript.language, 'javascript')
    assert.match(results.javascript.output, /title: .*雪/)
    assert.equal(results.yaml.type, 'YAML')
    assert.deepEqual(JSON.parse(results.yaml.output), { name: '雪', flags: [true, false] })
    assert.equal(results.toml.type, 'TOML')
    assert.deepEqual(JSON.parse(results.toml.output), { server: { port: '4321' } })
    assert.match(results.tomlInteger, /serialize a BigInt/)
    assert.equal(results.plist.type, 'PList')
    assert.deepEqual(JSON.parse(results.plist.output), { title: '雪' })
    assert.equal(results.xml.type, 'XML')
    assert.deepEqual(JSON.parse(results.xml.output), { site: { '-id': 'local', name: '雪' } })
    assert.equal(results.php.type, 'PHP')
    assert.deepEqual(JSON.parse(results.php.output), { name: 'test', count: 3 })
    assert.equal(results.empty.type, 'tools.inputCheckFailTips')
    assert.equal(results.empty.output, results.php.output)
    assert.equal(results.zero.type, 'JSON')
    assert.equal(results.false.type, 'JSON')
    assert.equal(results.zero.output, 'tools.parseFailTips')
    assert.equal(results.false.output, 'tools.parseFailTips')
    assert.deepEqual(JSON.parse(results.url.output).ParamObject, { tag: 'b', empty: '' })
    const generated = {
      typescript: ['typescript', /interface RootObject/, /items: Item\[\]/, /score: number/],
      go: ['go', /type AutoGenerated struct/, /Items\s+\[\]Items\s+`json:"items"`/, /Score\s+float64/],
      bson: ['go', /bson\.M\{/, /"items": bson\.A\{/, /"score": 1\.5/],
      java: ['java', /public class Root/, /private List<Item> items;/, /setScore\(Double score\)/],
      kotlin: ['kotlin', /data class Root\(/, /val items: List<Item>/, /val score: Double/],
      rust: ['rust', /#\[serde\(rename_all = "camelCase"\)\]/, /pub items: Vec<Item>/, /pub score: f64/],
      mysql: ['mysql', /CREATE TABLE generic_items/, /FOREIGN KEY \(generic_id\) REFERENCES generic\(id\)/, /score INT/],
      jsdoc: ['javascript', /@typedef \{object\} json/, /@property \{object\[\]\} items/, /@property \{number\} items\.score/],
    }
    for (const [output, [language, ...signatures]] of Object.entries(generated)) {
      assert.equal(results[output].type, 'JSON')
      assert.equal(results[output].language, language)
      for (const signature of signatures) assert.match(results[output].output, signature)
    }
    console.log('Original JSON tool parsed JSON5, PHP, PList, XML, YAML, TOML and URL, and reproduced sorting, stale empty output and scalar handling.')
    console.log('Original JSON tool generated TypeScript, Go structs, Go BSON, Java, Kotlin, Rust, MySQL and JSDoc.')
  } finally {
    win?.destroy()
  }
}

main().then(() => app.exit(0)).catch(error => { console.error(error); app.exit(1) })
