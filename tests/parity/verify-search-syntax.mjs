// Run with the pinned original checkout. The comparison uses its actual
// tokenizer and built-in themes. No UI process or package installation.
import { stripTypeScriptTypes } from "node:module"
import { logDecorations } from "../../src/components/Log/Ini.ts"
import { yamlColors } from "../../src/plugins/OpenSearch/Yaml.ts"
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {basename, join, resolve} from 'node:path'
import {pathToFileURL} from 'node:url'

const root = resolve(process.argv[2] || '../FlyEnv', 'node_modules/monaco-editor')
const version = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8')).version
assert.equal(version, '0.55.1', 'This check targets the pinned local Monaco')
const vsPath = join(root, 'esm/vs')
const include = relative => import(pathToFileURL(join(vsPath, relative)).href)
const {compile} = await include('editor/standalone/common/monarch/monarchCompile.js')
const {MonarchTokenizer} = await include('editor/standalone/common/monarch/monarchLexer.js')
const {TokenTheme} = await include('editor/common/languages/supports/tokenization.js')
const {TokenMetadata} = await include('editor/common/encodedTokenAttributes.js')
const {vs, vs_dark, hc_black, hc_light} = await include('editor/standalone/common/themes.js')
const {language: ini} = await include('basic-languages/ini/ini.js')
// yaml.js imports browser contributions for the editor and indentOnEnter.
// Load its unmodified language object only, so no browser, DOM or window is created.
const source = readFileSync(join(vsPath,'basic-languages/yaml/yaml.js'), 'utf8')
const start = source.indexOf('const language = ')
const end = source.indexOf('export { conf, language }')
assert.ok(start > 0 && end > start)
const languageOnly = source.slice(start, end) + '\nexport { language }\n'
const {language: yaml} = await import('data:text/javascript;base64,' + Buffer.from(languageOnly).toString('base64'))
const config = {
  getValue(key) { assert.equal(key, 'editor.maxTokenizationLineLength'); return 20000 },
  onDidChangeConfiguration() { return {dispose() {}} }
}
const themes = [vs_dark, vs, hc_black, hc_light].map(data => {
  assert.equal(data.inherit, false)
  const foreground = data.colors['editor.foreground']
  const background = data.colors['editor.background']
  // Same order as standaloneThemeService.js, tokenTheme getter.
  const rules = [{token: '', foreground, background}, ...data.rules]
  const tokenTheme = TokenTheme.createFromRawTokenTheme(rules, data.encodedTokensColors ?? [])
  return {id: data.base, foreground, background, tokenTheme}
})
function styles(token) {
  return Object.fromEntries(themes.map(({id, tokenTheme}) => {
    const metadata = tokenTheme.match(1, token)
    const color = tokenTheme.getColorMap()[TokenMetadata.getForeground(metadata)]
    return [id, color.toString()]
  }))
}
// Load the production theme builder without starting an NSH window.
const src = new URL("../../src/", import.meta.url)
const palette = JSON.parse(readFileSync(new URL("theme/tokens.json", src), "utf8"))
const appearance = stripTypeScriptTypes(readFileSync(new URL("theme/index.ts", src), "utf8"))
  .replace('import { setColorScheme, setTheme } from "nsh"', 'const setColorScheme = () => {}')
  .replace('import themeTokens from "./tokens.json"', 'const themeTokens = ' + JSON.stringify(palette))
  .replaceAll("export ", "")
let colors
const apply = new Function("setTheme", appearance + "\nreturn applyAppearance")(result => { colors = result.cssVars })

const {Registry} = await include("platform/registry/common/platform.js")
const {Extensions} = await include("platform/theme/common/colorUtils.js")
const {Color} = await include("base/common/color.js")
await include("editor/common/core/editorColorRegistry.js")
const registry = Registry.as(Extensions.ColorContribution)
for (const [data, type] of [[vs, "light"], [vs_dark, "dark"], [hc_black, "hcDark"], [hc_light, "hcLight"]]) {
  const theme = {
    type, getColor(id) {
      return data.colors[id] ? Color.fromHex(data.colors[id]) : registry.resolveDefaultColor(id, theme)
    }
  }
  const choice = data.base === "vs" ? "vs-light" : data.base
  apply("dark", "blue", undefined, choice)
  for (const [key, id] of [
    ["log-line-number", "editorLineNumber.foreground"],
    ["log-current-number", "editorLineNumber.activeForeground"]
  ]) {
    assert.equal(colors.dark[key], theme.getColor(id).toString(), choice + " " + key)
  }
  const lines = ["{}", "{[{}]}"]
  const view = {start: {line: 1, column: 0}, end: {line: 1, column: 6}}
  for (const marks of [logDecorations(lines, view, "monaco", choice), yamlColors(lines, view, choice)]) {
    assert.equal(marks.length, 6)
    for (const [i, level] of [1, 2, 3, 3, 2, 1].entries()) {
      const expected = theme.getColor("editorBracketHighlight.foreground" + level)
      assert.equal(colors.dark[marks[i].class.slice(5)], expected.toString(), choice + " level " + level)
    }
  }
}

let failures = 0
function samples(language, grammar, lines) {
  const lexer = new MonarchTokenizer({}, {}, language, compile(language, grammar), config)
  let state = lexer.getInitialState()
  const tokens = lines.map(line => {
    const result = lexer.tokenize(line, true, state)
    state = result.endState
    return result.tokens
  })
  lexer.dispose()
  const snapshot = lines.slice()
  // Query distant rows before painting the whole file, then scroll upward.
  const last = lines.length - 1
  const range = { start: { line: 0, column: 0 }, end: { line: last, column: lines[last].length } }
  for (const {id} of themes) {
    const choice = id === "vs" ? "vs-light" : id
    apply("light", "blue", undefined, choice)
    const paint = view => language === "yaml"
      ? yamlColors(lines, view, choice)
      : logDecorations(lines, view, "monaco", choice)
    const rows = lines.map((line, i) => ({
      start: { line: i, column: 0 }, end: { line: i, column: line.length }
    })).reverse().map(paint).reverse()
    const marks = paint(range)
    assert.deepEqual(rows.flat(), marks, language + " must keep its state across scrolling")
    assert.deepEqual(snapshot, lines, "highlighting is read-only")
    const classes = lines.map(line => Array(line.length))
    for (const {range: {start, end}, class: tag} of marks) {
      assert.equal(start.line, end.line)
      assert.ok(0 <= start.column && start.column < end.column && end.column <= lines[end.line].length)
      const row = lines[start.line]
      for (const offset of [start.column, end.column]) {
        assert.ok(!(/[\ud800-\udbff]/.test(row[offset - 1]) && /[\udc00-\udfff]/.test(row[offset])), row)
      }
      classes[start.line].fill(tag, start.column, end.column)
    }
    for (const [i, line] of lines.entries()) {
      for (const [j, {offset, type}] of tokens[i].entries()) {
        const expected = styles(type)[id]
        const stop = tokens[i][j + 1]?.offset ?? line.length
        for (let x = offset; x < stop; x++) {
          const tag = classes[i][x] ?? "text-log-text"
          if (/\s/.test(line[x])) continue
          // Monaco's separate bracket-pair decoration paints over lexer tokens.
          if (tag.startsWith("text-log-bracket") || tag === "text-log-hc-bracket") {
            assert.ok("[]{}()".includes(line[x]), line)
            continue
          }
          const token = tag.slice(5)
          const normal = colors.light[token]
          assert.ok(normal && normal === colors.dark[token], [id, tag, normal, colors.dark[token]])
          if (normal.toLowerCase() !== expected) {
            failures++
            console.error(id, language, i + 1, x, type, expected, tag, normal)
            break
          }
        }
      }
    }
  }
  console.log(language, lines.length, "lines across", themes.length, "Monaco themes checked")
}
samples('yaml', yaml, [
  'cluster.name: flyenv-opensearch',
  'node.name: "flyenv-node"',
  "plugins.security.ssl.http.pemcert_filepath: 'node.pem'",
  'plugins.security.disabled: true # local',
  'plugins.security.disabled: false  # local',
  'enable: TRUE',
  'switch: yes',
  'quoted: "true"',
  'http.port: 9200',
  'http.port: 9200 # port',
  'ratio: 0.75',
  'hex: 0x11',
  'node.roles: [cluster_manager, data, "ingest", true, 7]',
  'items: [false, true , 0, -4, 0.5, null, "abc#xyz"] # modes',
  'discovery.seed_hosts:',
  '  - 127.0.0.1',
  '  - host:9200',
  '  - "local"',
  '  - false',
  '  - 1',
  '  - name: primary',
  '    port: 9300',
  '    enabled: false # inherited',
  'http:',
  '  host: 0.0.0.0',
  '  port: 9200',
  'plugins:',
  '  security:',
  '    disabled: true',
  '  "quoted.name": config',
  '  # indented comment',
  '# comment',
  'cluster.name: fly#env',
  'cluster.name: fly # env',
  'cluster.name: "fly # env" # comment',
  'special: # comment only',
  'path.logs: /Users/fixture/logs',
  'path.data: /tmp/Library/Application Support/FlyEnv # location',
  'path.data: "C:\\\\db\\\\search"',
  'network.host: 127.0.0.1',
  'address: https://localhost:9200/api#fragment',
  'path.data: ${path.home}/data',
  'node.name: ${HOSTNAME}',
  'path.logs: "${OPENSEARCH_HOME}/logs"',
  'node.roles: [${HOSTNAME}, "${OPENSEARCH_HOME}"]',
  'network: { name: hello, ok: false }',
  'missingSpace:yes',
  'multi: |',
  '  line one',
  '  line two',
  'end: normal',
  '节点.名称: 搜索🔍',
  '密码: "🌳#叶" # 注释',
  'clé: 中文é',
  'description: |',
  '  # text',
  '  value: 9200',
  '  true',
  '  9200',
  'message: >-',
  '  1',
  '  description: 哦',
  '  # comment inside string',
  'description: | # literal',
  '  index: public',
  '  true',
  'node.roles: [',
  '  true, false, 7,',
  '  "ingest", data',
  ']',
  'node.attr: {',
  '  zone: hello,',
  '  ids: [1, 2, 3],',
  '  active: true,',
  '  type: backend',
  '}',
  'node.attr: {"name":"search","port":9200}',
  'roles: ["x:y", "z#u"]',
  "host: 'it''s #slot'",
  'node.name: "测试\\u4e2d"',
  '---',
  'layout: !str example',
  'default: &common',
  '  type: native',
  'nested: *common',
  '...',
  '%YAML 1.2',
  'empty: []',
  'description: "incomplete',
  'trailing: true  ',
  'node.attr: [x, y,',
  '  { role: "ingest", version: 7 },',
  '  last] # comment',
  '"foo" : true',
  "'flag'  : false",
  '"demo\\"name": yes',
  'value: "半截\\n\\t',
  'desc: >-',
  '',
  '# comment',
  'http.port: 9200',
  '  inside',
  'next: ok'
])
samples('ini', ini, [
  'cluster.name: flyenv-1',
  'http.port: 9200',
  'plugins.security.disabled: true',
  'env = "development"',
  'no_analytics = true',
  '[server]',
  'data-dir = /path1',
  'api-port=8108',
  'ZINC_SERVER_PORT=4080',
  'key.name = false',
  'path.logs = ${path.home}/logs',
  'rootLogger.level = info',
  '-Xms512m',
  '# comment',
  '  # indent',
  '; comment',
  'key=1 # comment',
  '  X=2',
  '[2026-02-18 12:00:00] [INFO] started 9.5.1',
  'INFO hello true "abc" 1234',
  'constructor=1',
  'toString = "text"',
  '__proto__ = data',
  '[]',
  '{',
  '  port = 8108',
  '  [server]',
  '}',
  'server = "😀 # 🫖"',
  'test = "unfinished'
])

// At the original editor.maxTokenizationLineLength boundary the lexer keeps
// its old state. An ignored closing delimiter must not affect the next line.
for (const language of ["ini", "yaml"]) {
  const paint = (lines, range) => language === "yaml"
    ? yamlColors(lines, range, "vs-dark")
    : logDecorations(lines, range, "monaco", "vs-dark")
  for (const size of [19999, 20000, 120000]) {
    const lines = ["{", "}".padEnd(size), "[]"]
    const marks = paint(lines, { start: { line: 0, column: 0 }, end: { line: 2, column: 2 } })
    assert.equal(marks.some(mark => mark.range.start.line === 1), size < 20000)
    assert.equal(marks.at(-1).class, size < 20000 ? "text-log-bracket" : "text-log-bracket-2")
  }
}

// Keep a non-BMP character together during an invalid escape. Monaco
// splits its two UTF-16 units, which would cut an NSH decoration in half.
const emoji = 'word: "a\\🚩b中"'
const flag = emoji.indexOf("🚩")
const invalid = yamlColors([emoji], {
  start: {line: 0, column: 0}, end: {line: 0, column: emoji.length}
}, "vs-light")
assert.ok(invalid.some(({range}) => range.start.column <= flag && range.end.column >= flag + 2))
assert.ok(invalid.every(({range}) => range.start.column !== flag + 1 && range.end.column !== flag + 1))

// Optionally verify files from unpacked, unmodified distributions. Only
// OpenSearch's opensearch.yml uses YAML in the original configuration UI.
for (const file of process.argv.slice(3)) {
  const lines = readFileSync(file, "utf8").split(/\r?\n/)
  if (basename(file) === "opensearch.yml") samples("yaml", yaml, lines)
  else samples("ini", ini, lines)
}

assert.equal(failures, 0, "Editor token differences")
