// node --test crates/modules/mcp/tests/stdio.test.mjs
// Optional parity check: FLYENV_REFERENCE_SDK=.../node_modules/@modelcontextprotocol/sdk
import { test } from 'node:test'
import assert from 'node:assert/strict'
import { createServer } from 'node:http'
import { once } from 'node:events'
import { mkdtempSync, copyFileSync, rmSync, existsSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { createInterface } from 'node:readline'
import { spawn } from 'node:child_process'
import { tmpdir } from 'node:os'
import { randomUUID } from 'node:crypto'

const base = dirname(fileURLToPath(import.meta.url))
const name = 'flyenv-mcp-stdio.mjs'
const source = process.env.FLYENV_TEST_STDIO_SCRIPT ||
  [join(base, '../src', name), join(base, '..', name)].find(existsSync)
const protocolVersion = '2025-11-25'
const clientInfo = { name: 'flyenv-mcp-bridge', version: '1.0.0' }
const serverInfo = { name: 'flyenv-mcp-stdio-bridge', version: '1.0.0' }
const capabilities = { tools: {}, resources: {} }
const upstream = { protocolVersion, capabilities, serverInfo: { name: 'flyenv', version: '1.0.0' } }
const tools = [{ name: 'example', inputSchema: { type: 'object' } }]
const resources = [{ name: 'Example', uri: 'flyenv://example' }]
const contents = [{ uri: resources[0].uri, text: '示例' }]
const token = randomUUID()

async function serve(t, handler) {
  const server = createServer(handler)
  server.listen(0, '127.0.0.1')
  await once(server, 'listening')
  t.after(() => {
    server.close()
    server.closeAllConnections()
  })
  return 'http://127.0.0.1:' + server.address().port
}

function sandbox(t, endpoint) {
  const dir = mkdtempSync(join(tmpdir(), 'flyenv mcp '))
  t.after(() => rmSync(dir, { recursive: true, force: true }))
  const script = join(dir, name)
  copyFileSync(source, script)
  return {
    script, cwd: dir,
    env: { HOME: dir, FLYENV_MCP_TOKEN: token, FLYENV_MCP_URL: endpoint }
  }
}

function run(t, endpoint, overrides) {
  const { script, cwd, env } = sandbox(t, endpoint)
  const child = spawn(process.execPath, [script], { cwd, env: { ...env, ...overrides } })
  const done = once(child, 'close')
  t.after(() => { if (child.exitCode == null) child.kill('SIGKILL') })
  let stderr = ''
  child.stderr.on('data', data => { stderr += data })
  const output = createInterface({ input: child.stdout })[Symbol.asyncIterator]()
  function send(id, method, params) {
    child.stdin.write(JSON.stringify({ jsonrpc: '2.0', id, method, params }) + '\n')
  }
  async function read() {
    const line = await output.next()
    assert.ok(!line.done, 'unexpected stdio closure: ' + stderr)
    return JSON.parse(line.value)
  }
  async function end(code = 0) {
    if (!child.stdin.writableEnded) child.stdin.end()
    const [status, signal] = await done
    assert.equal(signal, null)
    assert.equal(status, code, stderr)
    assert.equal(stderr.includes(token), false)
    if (!code) assert.equal(stderr, '')
    return stderr
  }
  return { child, send, read, done, end }
}

function json(res, id, result) {
  res.writeHead(200, { 'Content-Type': 'application/json;charset=utf-8' })
  res.end(JSON.stringify({ jsonrpc: '2.0', id, result }))
}

async function rpc(t, handler) {
  return serve(t, async (req, res) => {
    assert.equal(req.method, 'POST')
    assert.equal(req.headers.authorization, 'Bearer ' + token)
    assert.equal(req.headers['content-type'], 'application/json')
    assert.match(req.headers.accept, /text\/event-stream/)
    const chunks = []
    for await (const chunk of req) chunks.push(chunk)
    const msg = JSON.parse(Buffer.concat(chunks))
    if (msg.method === 'initialize') {
      assert.deepEqual(msg.params, { clientInfo, protocolVersion, capabilities: {} })
      return json(res, msg.id, upstream)
    }
    assert.equal(req.headers['mcp-protocol-version'], protocolVersion)
    if (msg.method === 'notifications/initialized') {
      assert.equal(msg.id, undefined)
      return res.writeHead(202).end()
    }
    return handler(msg, res)
  })
}

test('stdio handshake and four original methods across JSON and SSE, preserving IDs and errors', { timeout: 8000 }, async t => {
  const seen = []
  const endpoint = await rpc(t, (msg, res) => {
    seen.push(msg.method)
    const { id, method, params } = msg
    if (method === 'tools/list') {
      assert.equal(params, undefined)
      return json(res, id, { tools })
    }
    if (method === 'tools/call') {
      if (params.name === 'error') {
        res.writeHead(200, { 'content-type': 'application/json' })
        return res.end(JSON.stringify({ jsonrpc: '2.0', id, error: { code: -32602, message: 'Invalid params' } }))
      }
      if (params.name === 'denied') return res.writeHead(401).end(token)
      assert.deepEqual(params, { name: 'example', arguments: { label: '多行\n输入' } })
      const content = [{ type: 'text', text: params.arguments.label }]
      res.writeHead(200, { 'content-type': 'text/event-stream; charset=utf-8' })
      res.write(':keepalive\r\n\r\ndata: {"jsonrpc":"2.0","method":"notifications/message"}\r\n\r\n')
      const chunk = Buffer.from('event: message\r\ndata: ' + JSON.stringify({ jsonrpc: '2.0', id, result: { content, isError: true } }) + '\r\n\r\n')
      const split = chunk.indexOf(Buffer.from('多')) + 1
      res.write(chunk.subarray(0, split))
      return setTimeout(() => res.end(chunk.subarray(split)), 40)
    }
    if (method === 'resources/list') return json(res, id, { resources })
    assert.equal(method, 'resources/read')
    assert.deepEqual(params, { uri: contents[0].uri })
    json(res, id, { contents })
  })
  const { send, read, end } = run(t, endpoint)
  send(0, 'initialize', { protocolVersion: '2025-03-26', clientInfo, capabilities: {} })
  assert.deepEqual(await read(), { jsonrpc: '2.0', id: 0, result: { protocolVersion: '2025-03-26', serverInfo, capabilities } })
  send(undefined, 'notifications/initialized')
  send(1, 'ping')
  assert.deepEqual((await read()).result, {})
  send('a', 'tools/list', { cursor: 'ignored' })
  assert.deepEqual((await read()).result, { tools })
  send('b', 'tools/call', { name: 'example', arguments: { label: '多行\n输入' } })
  send(2, 'resources/list')
  send('c', 'resources/read', { uri: contents[0].uri, _meta: { extra: true } })
  const replies = [await read(), await read(), await read()]
  assert.deepEqual(replies.find(m => m.id === 'b').result, { content: [{ type: 'text', text: '多行\n输入' }], isError: true })
  assert.deepEqual(replies.find(m => m.id === 2).result, { resources })
  assert.deepEqual(replies.find(m => m.id === 'c').result, { contents })
  send(3, 'tools/call', { name: 'error' })
  assert.equal((await read()).error.code, -32602)
  send(4, 'tools/call', { name: 'denied' })
  const failure = await read()
  assert.equal(failure.error.code, -32603)
  assert.ok(!JSON.stringify(failure).includes(token))
  send(5, 'tools/call', { arguments: {} })
  assert.equal((await read()).error.code, -32602)
  send(6, 'prompts/list')
  assert.equal((await read()).error.code, -32601)
  assert.deepEqual(seen.sort(), ['resources/list', 'resources/read', 'tools/call', 'tools/call', 'tools/call', 'tools/list'])
  await end()
})

test('missing token, HTTP denial and redirect fail without leaking diagnostics or credentials', { timeout: 8000 }, async t => {
  let count = 0
  const endpoint = await serve(t, (req, res) => {
    count++
    if (req.url === '/redirect') return res.writeHead(302, { location: '/elsewhere' }).end()
    res.writeHead(403).end(token)
  })
  for (const [suffix, env] of [['', { FLYENV_MCP_TOKEN: '' }], ['/?secret=' + token], ['/redirect']]) {
    const { child, done, end } = run(t, endpoint + suffix, env)
    let out = ''
    child.stdout.on('data', b => { out += b })
    await done
    assert.ok((await end(1)).includes('[flyenv-mcp-stdio]'))
    assert.equal(out, '')
  }
  assert.equal(count, 2)
})

test('stdin EOF and cancellation release pending requests without retries', { timeout: 8000 }, async t => {
  let entered
  const response = () => new Promise(resolve => { entered = resolve })
  const endpoint = await rpc(t, (_msg, res) => entered(res))
  const { child, send, read, end } = run(t, endpoint)
  const first = response()
  send(1, 'tools/list')
  const cancelled = once(await first, 'close')
  send(undefined, 'notifications/cancelled', { requestId: 1 })
  await cancelled
  send(2, 'ping')
  assert.equal((await read()).id, 2)
  const second = response()
  send(3, 'resources/list')
  const disconnected = once(await second, 'close')
  child.stdin.end()
  await disconnected
  await end()
})

const sdk = process.env.FLYENV_REFERENCE_SDK
test('reference SDK stateless transport and stdio client interoperate', { skip: !sdk, timeout: 12000 }, async t => {
  const load = file => import(pathToFileURL(join(sdk, 'dist/esm', file + '.js')))
  const { Server } = await load('server/index')
  const { StreamableHTTPServerTransport } = await load('server/streamableHttp')
  const { Client } = await load('client/index')
  const { StdioClientTransport } = await load('client/stdio')
  const types = await load('types')
  const endpoint = await serve(t, async (req, res) => {
    assert.equal(req.headers.authorization, 'Bearer ' + token)
    const transport = new StreamableHTTPServerTransport({ sessionIdGenerator: undefined })
    const server = new Server(upstream.serverInfo, { capabilities })
    server.setRequestHandler(types.ListToolsRequestSchema, async () => ({ tools }))
    server.setRequestHandler(types.CallToolRequestSchema, async () => ({ content: [{ type: 'text', text: 'ok' }] }))
    server.setRequestHandler(types.ListResourcesRequestSchema, async () => ({ resources }))
    server.setRequestHandler(types.ReadResourceRequestSchema, async () => ({ contents }))
    res.on('close', () => { void transport.close(); void server.close() })
    await server.connect(transport)
    await transport.handleRequest(req, res)
  })
  const { script, env, cwd } = sandbox(t, endpoint)
  const transport = new StdioClientTransport({ command: process.execPath, args: [script], env, cwd })
  const client = new Client({ name: 'test-client', version: '1.0.0' })
  t.after(() => client.close())
  await client.connect(transport)
  assert.deepEqual(client.getServerVersion(), serverInfo)
  assert.deepEqual((await client.listTools()).tools, tools)
  assert.equal((await client.callTool({ name: 'example', arguments: {} })).content[0].text, 'ok')
  assert.deepEqual((await client.listResources()).resources, resources)
  assert.deepEqual((await client.readResource({ uri: resources[0].uri })).contents, contents)
})
