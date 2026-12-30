import type { Site } from "./Wire"

// Host/Tomcat/Edit.vue and Host/Tomcat/site.ts. Only this editor normalizes
// a URL. Reordering or changing a registration's comment cannot change its port.
export function validateSite(draft: Site, registered: readonly Site[]) {
  const proposed = draft.name.trim()
  const host = URL.parse(proposed.includes("http") ? proposed : "https://" + proposed)
  const name = host?.hostname ?? proposed
  const manual = draft.useSSL && !draft.autoSSL
  const invalid = new Set<string>()
  if (!name || name.split(".").some(part => !/^[A-Za-z0-9](?:[A-Za-z0-9-]{0,61}[A-Za-z0-9])?$/.test(part))
    || registered.some(item => item.id !== draft.id && item.name.trim().toLowerCase() === name.toLowerCase())) {
    invalid.add("domain")
  }
  if (!draft.root.trim()) invalid.add("root")
  if (!Number.isInteger(draft.port.tomcat) || !draft.port.tomcat) invalid.add("http")
  if (draft.useSSL && (!Number.isInteger(draft.port.tomcat_ssl) || !draft.port.tomcat_ssl)) invalid.add("https")
  if (manual && !draft.ssl.cert.trim()) invalid.add("cert")
  if (manual && !draft.ssl.key.trim()) invalid.add("key")
  const seen = new Set<string>()
  for (const row of draft.tomcat.contexts) {
    const path = row.path
    const malformed = path !== "/" && (!path.startsWith("/") || path.slice(1).split("/").some(
      part => part === "." || part === ".." || !/^[A-Za-z0-9._~-]+$/.test(part)))
    if (malformed || seen.has(path)) invalid.add("path-" + row.id)
    if (!row.docBase) invalid.add("base-" + row.id)
    seen.add(path)
  }
  return { name, invalid }
}
