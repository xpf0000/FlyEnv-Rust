import { strict as assert } from "node:assert"
import { constants, generateKeyPairSync, privateEncrypt, publicDecrypt } from "node:crypto"
import { registerHooks } from "node:module"
import { resolve } from "node:path"
import { pathToFileURL } from "node:url"

const original = pathToFileURL(resolve(process.argv[2] ?? "../FlyEnv", "src/shared/license.ts")).href
const { privateKey, publicKey } = generateKeyPairSync("rsa", { modulusLength: 2048 })
const fixture = {
  decrypt: (_original, encrypted) => publicDecrypt({ key: publicKey, padding: constants.RSA_PKCS1_PADDING }, encrypted),
  machine: async () => "synthetic-host-identity",
}
globalThis.licenseFixture = fixture
const syntheticCrypto = "data:text/javascript,export const publicDecrypt=globalThis.licenseFixture.decrypt"
const syntheticMachine = "data:text/javascript,export const machineId=()=>globalThis.licenseFixture.machine()"
const hooks = registerHooks({ resolve(name, context, next) {
  if (context.parentURL === original && name === "crypto") return { url: syntheticCrypto, shortCircuit: true }
  if (context.parentURL === original && name === "./machineId") return { url: syntheticMachine, shortCircuit: true }
  return next(name, context)
} })
try {
  const license = await import(original)
  const code = privateEncrypt({ key: privateKey, padding: constants.RSA_PKCS1_PADDING }, Buffer.from(await fixture.machine())).toString("base64")
  assert.equal(await license.verifyLicenseCode(code), true)
  assert.equal(await license.verifyLicenseCode("not-an-activation-code"), false)
  assert.equal(await license.verifyLicenseCode(), false)
  fixture.machine = async () => "another-synthetic-identity"
  assert.equal(await license.verifyLicenseCode(code), false)
  fixture.machine = async () => { throw new Error("no fixture identity") }
  assert.equal(await license.verifyLicenseCode(code), false)
} finally {
  hooks.deregister()
  delete globalThis.licenseFixture
}
console.log("Pinned license policy verified against a disposable RSA key and synthetic identities.")
