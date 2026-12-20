export const eapMethods = [
  "MD5", "POTP", "GTC", "TLS", "IKEv2", "SIM", "AKA", "AKA'", "TTLS",
  "PWD", "LEAP", "PSK", "FAST", "TEAP", "EKE", "NOOB", "PEAP",
]
export const phaseMethods = ["None", "MSCHAPV2"]

function escapeField(text: string) {
  return text.replace(/([\\;,:"])/g, "\\$1")
}

export function wifiPayload(p: {
  encryption: string; ssid: string; hidden: boolean; password: string
  method: string; identity: string; anonymous: boolean; phase: string
}) {
  if (!p.ssid) return ""
  const network = "WIFI:S:" + escapeField(p.ssid) + ";"
  if (p.encryption === "nopass") return network + ";"
  if (!p.password) return ""
  const credentials = network + "T:" + p.encryption + ";P:" + escapeField(p.password) + ";"
  const end = p.hidden ? "H:true;" : ";"
  if (p.encryption !== "WPA2-EAP") return credentials + end
  if (!p.method || (!p.identity && !p.anonymous) || (p.method === "PEAP" && !p.phase)) return ""
  const phase = p.phase && p.phase !== "None" ? "PH2:" + p.phase + ";" : ""
  const identity = p.anonymous ? "A:anon" : "I:" + escapeField(p.identity)
  return credentials + "E:" + p.method + ";" + phase + identity + ";" + end
}
