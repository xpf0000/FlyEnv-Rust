import { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import type { Operations } from "./Wire"


// Keep database operations independent of the host registry and web server modules.
export function mysqlSite(php: () => Promise<Installation[]>, running: (engine: string) => boolean) {
  const client = new ModuleClient<Installation, Operations>("hosts")
  const name = "phpmyadmin.test"
  return {
    php,
    async lookup() {
      const { revision, items } = await client.specific("sites", {})
      const site = items.find(item => item.name === name)
      if (!site) return { revision, exists: false }
      const result = { revision, exists: true, root: site.root }
      if (site.legacyReview || (!site.phpBin && !site.phpVersion)) return result
      const tls = site.useSsl
      const protocol = tls ? "https" : "http"
      const port = running("nginx") ? (tls ? site.httpsPort : site.httpPort)
        : running("apache") ? (tls ? site.apacheHttpsPort : site.apachePort) : undefined
      if (port) return { ...result, url: protocol + "://" + name + ":" + port }
      const active = (await client.specific("siteBindings", {})).find(row =>
        row.id === site.id && row.name === name && row.protocol === protocol)
      const url = active && await client.specific("siteUrl", active)
      return { ...result, url: url || undefined }
    },
    async create(root: string, revision: string, phpBin: string) {
      const useSsl = !!await client.specific("siteCertificateAuthority", {})
      const result = await client.specific("saveSite", { revision, site: {
        name, root, alias: "", phpBin, httpPort: 8080, httpsPort: 8443,
        apachePort: 8081, apacheHttpsPort: 8444, caddyPort: 8082, caddyHttpsPort: 8445,
        cert: "", key: "", useSsl, autoSsl: useSsl, details: { mark: "phpMyAdmin (FlyEnv)" },
      } })
      if (result.applyError) throw new Error(result.applyError)
    },
  }
}
