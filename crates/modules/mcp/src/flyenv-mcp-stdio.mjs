#!/usr/bin/env node
// FlyEnv stdio adapter. Single-file distribution, Node 18 or later.
// See FlyEnv c39c72d static/mcp/flyenv-mcp-stdio.mjs and SDK 1.32.0.
import { createInterface } from 'node:readline'
import { Readable } from 'node:stream'

const endpoint = process.env.FLYENV_MCP_URL || 'http://127.0.0.1:7682'
const token = process.env.FLYENV_MCP_TOKEN
if (!token?.trim()) {
  console.error('[flyenv-mcp-stdio] FLYENV_MCP_TOKEN is not set.')
  console.error('[flyenv-mcp-stdio] Please copy the token from FlyEnv MCP panel.')
  process.exit(1)
}

const versions = ['2025-11-25', '2025-06-18', '2025-03-26', '2024-11-05', '2024-10-07']
const pending = new Map()
const startup = new AbortController()
let version
let nextId = 0
let closed = false

// The stateless HTTP transport returns either one JSON response or an SSE
// stream. Ignore keepalives and notifications. Stop at this request's reply.
async function readReply(response, id) {
  const type = response.headers.get('content-type')?.split(';')[0].trim().toLowerCase()
  if (type === 'application/json') return response.json()
  if (type !== 'text/event-stream' || !response.body) {
    await response.body?.cancel()
    throw new Error('Invalid MCP response')
  }
  const stream = Readable.fromWeb(response.body)
  const lines = createInterface({ input: stream, crlfDelay: Infinity })
  try {
    let data = []
    for await (const line of lines) {
      if (line.startsWith('data:')) data.push(line.slice(5).replace(/^ /, ''))
      else if (!line && data.length) {
        const event = data.join('\n')
        data = []
        if (!event.trim()) continue
        const msg = JSON.parse(event)
        if (msg.id === id) return msg
      }
    }
    throw new Error('No MCP response')
  } finally {
    lines.close()
    stream.destroy()
  }
}

async function post(method, params, controller) {
  const headers = {
    Authorization: 'Bearer ' + token,
    Accept: 'application/json, text/event-stream',
    'Content-Type': 'application/json'
  }
  if (version) headers['MCP-Protocol-Version'] = version
  const id = method === 'notifications/initialized' ? undefined : nextId++
  const timer = setTimeout(() => controller.abort(new Error('Timeout')), 60_000)
  try {
    const response = await fetch(endpoint, {
      method: 'POST', headers, redirect: 'error', signal: controller.signal,
      body: JSON.stringify({ jsonrpc: '2.0', id, method, params })
    })
    if (!response.ok || id === undefined) {
      await response.body?.cancel()
      if (!response.ok) throw new Error('HTTP ' + response.status)
      return
    }
    const msg = await readReply(response, id)
    if (msg?.jsonrpc !== '2.0' || msg.id !== id) throw new Error('Unexpected MCP response')
    if (Number.isInteger(msg.error?.code) && typeof msg.error.message === 'string') {
      return { error: msg.error }
    }
    if (!object(msg.result)) throw new Error('Missing result')
    return { result: msg.result }
  } finally {
    clearTimeout(timer)
  }
}

function object(value) {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
}

async function connect() {
  const reply = await post('initialize', {
    protocolVersion: versions[0],
    clientInfo: { name: 'flyenv-mcp-bridge', version: '1.0.0' },
    capabilities: {}
  }, startup)
  version = reply.result?.protocolVersion
  if (!versions.includes(version)) throw new Error('Unsupported protocol')
  await post('notifications/initialized', undefined, startup)
}

async function dispatch(method, params, controller) {
  const invalid = { error: { code: -32602, message: 'Invalid params' } }
  switch (method) {
    case 'initialize':
      if (typeof params?.protocolVersion !== 'string' || !object(params.capabilities) ||
          typeof params.clientInfo?.name !== 'string' || typeof params.clientInfo?.version !== 'string') return invalid
      return { result: {
        protocolVersion: versions.includes(params.protocolVersion) ? params.protocolVersion : versions[0],
        serverInfo: { name: 'flyenv-mcp-stdio-bridge', version: '1.0.0' },
        capabilities: { tools: {}, resources: {} }
      } }
    case 'ping':
      return { result: {} }
    case 'tools/list':
    case 'resources/list':
      return post(method, undefined, controller)
    case 'tools/call':
      if (typeof params?.name !== 'string' ||
          (params.arguments !== undefined && !object(params.arguments))) return invalid
      return post(method, params, controller)
    case 'resources/read':
      if (typeof params?.uri !== 'string') return invalid
      return post(method, { uri: params.uri }, controller)
    default:
      return { error: { code: -32601, message: 'Method not found' } }
  }
}

function send(id, reply) {
  if (!closed) process.stdout.write(JSON.stringify({ jsonrpc: '2.0', id, ...reply }) + '\n')
}

async function handle(line) {
  let message
  try { message = JSON.parse(line) }
  catch { return send(null, { error: { code: -32700, message: 'Parse error' } }) }
  if (message?.jsonrpc !== '2.0' || typeof message.method !== 'string') return
  const { id, method, params } = message
  if (id === undefined) {
    if (method === 'notifications/cancelled') pending.get(params?.requestId)?.abort()
    return
  }
  if (!(typeof id === 'string' || Number.isSafeInteger(id)) || pending.has(id)) {
    return send(null, { error: { code: -32600, message: 'Invalid request' } })
  }
  const controller = new AbortController()
  pending.set(id, controller)
  try {
    const reply = await dispatch(method, params, controller)
    if (!controller.signal.aborted) send(id, reply)
  } catch {
    // Never echo HTTP bodies, request headers or environment values in diagnostics.
    if (!closed && (!controller.signal.aborted || controller.signal.reason?.message === 'Timeout')) {
      send(id, { error: { code: -32603, message: 'FlyEnv MCP request failed' } })
    }
  } finally {
    pending.delete(id)
  }
}

function close() {
  closed = true
  startup.abort()
  for (const task of pending.values()) task.abort()
  process.stdin.destroy()
}

process.stdout.on('error', close)
process.stdin.on('error', close)
process.on('SIGTERM', close)
process.on('SIGINT', close)
const input = createInterface({ input: process.stdin, crlfDelay: Infinity })
input.once('close', close)
const ready = connect().catch(() => {
  if (!closed) {
    console.error('[flyenv-mcp-stdio] Cannot connect to FlyEnv. Make sure the MCP Server is started.')
    process.exitCode = 1
  }
  close()
})
input.on('line', line => {
  void ready.then(() => { if (!closed) void handle(line) })
})
