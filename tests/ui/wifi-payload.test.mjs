import assert from "node:assert/strict"
import test from "node:test"
import { eapMethods, phaseMethods, wifiPayload } from "../../src/modules/Tools/WifiPayload.ts"

const base = { ssid: " 网 ", password: " p ", hidden: false, encryption: "WPA",
  method: "", phase: "", identity: "", anonymous: false }
const encode = patch => wifiPayload({ ...base, ...patch })
test("WQ2.personal preserves spaces and escapes delimiters in every credential", () => {
  assert.equal(encode({ ssid: "" }), "")
  assert.equal(encode({ password: "" }), "")
  assert.equal(encode({ encryption: "WEP", password: "" }), "")
  assert.equal(encode({ encryption: "nopass", hidden: true }), "WIFI:S: 网 ;;")
  assert.equal(encode({}), "WIFI:S: 网 ;T:WPA;P: p ;;")
  assert.equal(encode({ encryption: "WEP", hidden: true }), "WIFI:S: 网 ;T:WEP;P: p ;H:true;")
  const field = '\\;,:"'
  const escaped = String.raw`\\\;\,\:\"`
  assert.equal(encode({ ssid: field, password: field, identity: field, encryption: "WPA2-EAP", method: "TLS" }),
    `WIFI:S:${escaped};T:WPA2-EAP;P:${escaped};E:TLS;I:${escaped};;`)
})
test("WQ2.enterprise gates PEAP and distinguishes omitted phase from explicit None", () => {
  const enterprise = patch => encode({ encryption: "WPA2-EAP", method: "PEAP", identity: "id", ...patch })
  for (const missing of [{ phase: "" }, { method: "" }, { identity: "" }, { password: "" }, { ssid: "" }]) {
    assert.equal(enterprise({ phase: "None", ...missing }), "")
  }
  assert.deepEqual(phaseMethods, ["None", "MSCHAPV2"])
  assert.deepEqual(eapMethods, "MD5 POTP GTC TLS IKEv2 SIM AKA AKA' TTLS PWD LEAP PSK FAST TEAP EKE NOOB PEAP".split(" "))
  for (const method of eapMethods) {
    const prefix = `WIFI:S: 网 ;T:WPA2-EAP;P: p ;E:${method};`
    assert.equal(enterprise({ method, phase: "None" }), prefix + "I:id;;")
    if (method !== "PEAP") assert.equal(enterprise({ method, identity: "", anonymous: true }), prefix + "A:anon;;")
    assert.equal(enterprise({ method, phase: "MSCHAPV2", anonymous: true, hidden: true }),
      prefix + "PH2:MSCHAPV2;A:anon;H:true;")
  }
})
