import assert from 'node:assert/strict'
import { canonicalPayload, droppedPath, fileReader } from '../../src/modules/Tools/Base64File.ts'

for (const value of ['', 'AA==', 'AAE=', 'AAEC', '/w==', 'AP/+gA==']) {
  assert.equal(canonicalPayload(value), value)
  assert.equal(canonicalPayload('data:image/svg+xml;base64, \n' + value), value)
}
for (const bad of ['AB==', 'AAC=', '-_==', 'AA', 'A===', '=', 'https://localhost/', 'data:text/plain,AA==']) {
  assert.equal(canonicalPayload(bad), null)
}
for (let n = 0; n < 256; n++) {
  const text = Buffer.from([0, n]).toString('base64')
  assert.equal(canonicalPayload(text), text)
}
assert.equal(droppedPath(['file:///a%20b', 'file:///c']), '/a b')
for (const uri of ['file://host/path', 'file:///bad%', 'http://a']) assert.equal(droppedPath([uri]), undefined)
const pending = [], results = []
const reader = fileReader(() => new Promise((resolve, reject) => pending.push({ resolve, reject })),
  value => results.push(value), error => results.push(error))
const calls = [reader.load(), reader.load(), reader.load()]
pending[2].resolve('new')
pending[1].reject('stale')
pending[0].resolve('stale')
await Promise.all(calls)
const cancel = reader.load()
pending[3].resolve(null)
await cancel
const failed = reader.load()
pending[4].reject('read failed')
await failed
const closed = reader.load()
reader.dispose()
pending[5].resolve('closed')
await closed
assert.deepEqual(results, ['new', 'read failed'])
