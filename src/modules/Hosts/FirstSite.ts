import type { ModuleDefinition } from "../../core/AppModules"
import type { SiteServer } from "./SiteLogs"
import type { Site } from "./Wire"

const order = ["caddy", "nginx", "apache"] as const
type Engine = typeof order[number]
type Owner = Pick<ModuleDefinition, "service" | "monitor" | "initialize" | "groupControl" | "startupTargets">
export type SiteOwner = (id: Engine | "php-fpm") => Owner | undefined

function allowed(engine: Engine, site: Site) {
  const [http, https] = engine === "caddy" ? [site.caddyPort, site.caddyHttpsPort]
    : engine === "apache" ? [site.apachePort, site.apacheHttpsPort] : [site.httpPort, site.httpsPort]
  return (http ?? 0) >= 1024 || (site.useSsl && (https ?? 0) >= 1024)
}

// Host.ts only passes the complete list to reloadWebServer on add. Once a
// Web server has been chosen, an unavailable port or failed start must not
// start a different one. The selected PHP pool has its own outcome.
export async function startFirstSite(
  site: Site, installed: (id: SiteServer) => boolean, owner: SiteOwner,
  ready: () => Promise<boolean>, report: (cause: unknown) => void,
) {
  const engine = order.find(installed)
  const web = engine && allowed(engine, site) ? owner(engine) : undefined
  const php = site.phpBin ? owner("php-fpm") : undefined
  if ((!web && !php) || !await ready()) return

  async function prepareWeb() {
    return !!web && !web.monitor?.() && !!await web.initialize?.()
  }
  async function preparePool() {
    const targets = await php?.startupTargets?.()
    return targets?.find(row => row.kind === "service-version" && row.bin === site.phpBin)
  }
  const [initialized, pool] = await Promise.all([
    prepareWeb().catch(error => { report(error); return false }),
    preparePool().catch(error => { report(error); return undefined }),
  ])
  // Loading a cold owner can reveal a running server or a later site revision.
  if (!await ready()) return
  const startWeb = initialized && web && engine && owner(engine) === web && installed(engine)
    && !web.service?.disabled() && !web.monitor?.()
  const startPool = php && owner("php-fpm") === php && pool?.state() === "stopped"
  await Promise.all([
    startWeb ? web.groupControl?.("start", false).catch(report) : undefined,
    startPool ? pool.run("start", false).catch(report) : undefined,
  ])
}
