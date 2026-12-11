// Compare the original Hash Text store to independent digest vectors.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const { createHash } = require('node:crypto')
const { createRequire } = require('node:module')
const path = require('node:path')
const vm = require('node:vm')

const original = path.resolve(process.argv[2] ?? '../FlyEnv')
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
const filename = 'src/render/components/Tools/HashText/store.ts'
const originalRequire = createRequire(path.join(original, 'package.json'))
const { transformSync } = originalRequire('esbuild')
const source = execFileSync('git', ['-C', original, 'show', `${pin}:${filename}`], { encoding: 'utf8' })
const { code } = transformSync(source, { loader: 'ts', format: 'cjs', target: 'node22' })

const clipboard = []
const feedback = []
const modules = {
  vue: originalRequire('vue'),
  'crypto-js': originalRequire('crypto-js'),
  '@/util/Element': { MessageSuccess: key => feedback.push(key) },
  '@lang/index': { I18nT: key => key },
  '@/util/NodeFn': { clipboard: { writeText: value => clipboard.push(value) } },
}
const moduleExports = { exports: {} }
const evaluate = vm.runInNewContext(`(function (require, module, exports) { ${code}\n})`)
evaluate(name => modules[name], moduleExports, moduleExports.exports)
const store = moduleExports.exports.default

const algorithms = ['MD5', 'SHA1', 'SHA256', 'SHA224', 'SHA512', 'SHA384', 'SHA3', 'RIPEMD160']
const encodings = ['Bin', 'Hex', 'Base64', 'Base64url']
assert.deepEqual(Object.keys(store.algoList), algorithms)
assert.deepEqual(Array.from(store.digestList, row => row.value), encodings)
assert.equal(store.digest, 'Hex')

// Obtained separately with OpenSSL 3.6.5 dgst -keccak-512 -binary.
const vectors = [
  ['', '0eab42de4c3ceb9235fc91acffe746b29c29a8c366b7c60e4e67c466f36a4304c00fa9caf9d87976ba469bcbe06713b435f091ef2769fb160cdab33d3670680e'],
  ['你好abc\r\n', 'fa7269a69c064cb1609837c0846b0ab0a453d0b794fc222431108ab80822364a6bb6b708773942e60a979fbb65e9960b7372dea988aa15015eb45775f3c2ba2d'],
]
for (const [input, keccak] of vectors) {
  store.text = input
  assert.notEqual(keccak, createHash('sha3-512').update(input).digest('hex'))
  for (const algo of algorithms) {
    const expected = algo === 'SHA3'
      ? Buffer.from(keccak, 'hex')
      : createHash(algo.toLowerCase()).update(input).digest()
    for (const encoding of encodings) {
      store.digest = encoding
      const digest = encoding === 'Bin'
        ? Array.from(expected, byte => byte.toString(2).padStart(8, '0')).join('')
        : expected.toString(encoding.toLowerCase())
      assert.equal(store.hashText(algo), digest, `${algo}/${encoding}`)
    }
  }
}
store.copy('SHA3')
assert.deepEqual(clipboard, [Buffer.from(vectors[1][1], 'hex').toString('base64url')])
assert.deepEqual(feedback, ['base.success'])
console.log('Original Hash Text matched all eight algorithms, four encodings and the Keccak-512 vectors.')
