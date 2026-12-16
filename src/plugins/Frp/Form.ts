// FlyEnv c39c72d plugins/frpc/render/Proxies.vue.
import type { ProxyInput, ProxyRow } from "./frpc/Wire"
import { tr } from "./lang"

export const types = ["tcp", "udp", "http", "https", "tcpmux"]
export const label = (type: string) => type === "tcpmux" ? tr("tcpMux") : type
export const remote = (type: string) => type === "tcp" || type === "udp"

export function formFor(row?: ProxyRow) {
  return {
    name: row?.name ?? "", type: row?.type ?? "tcp", localIP: row?.localIP ?? "127.0.0.1",
    localPort: String(row?.localPort ?? 8080), remotePort: String(row?.remotePort || 6080),
    domains: row?.customDomains.join("\n") ?? "", crtPath: row?.crtPath ?? "", keyPath: row?.keyPath ?? "",
  }
}

// Rust validates the range and localizes errors. Send malformed numeric input
// as an invalid port instead of failing JSON decoding before validation.
function port(text: string) {
  const n = Number(text)
  return Number.isSafeInteger(n) ? n : 0
}

export function payload(form: ReturnType<typeof formFor>): ProxyInput {
  const type = form.type
  return {
    name: form.name.trim(), type, localIP: form.localIP.trim(), localPort: port(form.localPort),
    remotePort: remote(type) ? port(form.remotePort) : 0,
    customDomains: remote(type) ? [] : form.domains.split(/\r?\n/).map(value => value.trim()).filter(Boolean),
    crtPath: type === "https" ? form.crtPath.trim() : "", keyPath: type === "https" ? form.keyPath.trim() : "",
    multiplexer: type === "tcpmux" ? "httpconnect" : "",
  }
}
