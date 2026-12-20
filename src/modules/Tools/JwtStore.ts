import { signal } from "nsh"
import type { ToolClient } from "./Client"
import type { JwtAlgorithm } from "./Wire"

export const algorithms: JwtAlgorithm[] = ["none", "HS256", "HS384", "HS512"]
const format = (value: object) => JSON.stringify(value, null, 2)

function parse(text: string): Record<string, unknown> {
  const value = JSON.parse(text)
  if (!value || Array.isArray(value) || typeof value !== "object") throw new Error("Invalid JSON object")
  return value
}

function fields() {
  return {
    algorithm: signal<JwtAlgorithm>("HS256"),
    secret: signal("your-256-bit-secret"),
    header: signal(""),
    payload: signal(""),
    token: signal(""),
    error: signal(""),
  }
}

export function createJwtStore(client: ToolClient) {
  const encode = fields()
  const decode = fields()
  const verified = signal(false)
  encode.header.set(format({ alg: "HS256", typ: "JWT" }))
  encode.payload.set(format({ sub: "1234567890", name: "FlyEnv", iat: 1516239022 }))

  // Invalid edits leave the most recent signable snapshot available, even
  // when its bridge reply hasn't arrived yet.
  let latest = Promise.resolve("")
  let revision = 0
  let validation = 0
  function create(algorithm?: JwtAlgorithm) {
    const current = ++revision
    if (algorithm) encode.algorithm.set(algorithm)
    try {
      const source = parse(encode.header())
      const header = { ...source, alg: encode.algorithm(), typ: source.typ || "JWT" }
      if (algorithm) encode.header.set(format(header))
      const payload = parse(encode.payload())
      encode.error.set("")
      const request = client.specific("jwtSign", {
        header: JSON.stringify(header), payload: JSON.stringify(payload),
        algorithm: encode.algorithm(), secret: encode.secret(),
      })
      latest = request.then(({ text }) => {
        if (request === pending) encode.token.set(text)
        return text
      }, () => {
        if (current === revision) encode.error.set("JWT signing failed")
        return encode.token()
      })
      pending = request
    } catch (error) {
      encode.error.set(error instanceof Error ? error.message : "Invalid JSON")
    }
  }
  let pending: Promise<{ text: string }> | undefined

  async function verify(current = ++validation) {
    const parts = decode.token().trim().split(".")
    const secret = decode.secret()
    try {
      if (parts.length !== 3) throw new Error("JWT must contain header, payload and signature")
      const raw = await client.specific("jwtRead", { header: parts[0], payload: parts[1] })
      if (current !== validation) return
      const header = parse(raw.header)
      const payload = parse(raw.payload)
      const name = String(header.alg || decode.algorithm())
      const algorithm = algorithms.find(item => item === name)
      if (!algorithm) throw new Error(name + " is not supported")
      decode.algorithm.set(algorithm)
      const expected = await client.specific("jwtSign", { ...raw, secret, algorithm })
      if (current !== validation) return
      decode.header.set(format(header))
      decode.payload.set(format(payload))
      verified.set(expected.text.split(".")[2] === parts[2])
      decode.error.set("")
    } catch (error) {
      if (current !== validation) return
      verified.set(false)
      decode.header.set("")
      decode.payload.set("")
      decode.error.set(error instanceof Error ? error.message : "Invalid JWT")
    }
  }

  async function transfer() {
    const current = ++validation
    const secret = encode.secret()
    const token = await latest
    if (current !== validation) return
    decode.token.set(token)
    decode.secret.set(secret)
    await verify(current)
  }

  create()
  void transfer()
  return { encode, decode, verified, create, verify, transfer }
}
