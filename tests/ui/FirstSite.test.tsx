import { expect, test } from "nsh/test"
import { startFirstSite, type SiteOwner } from "../../src/modules/Hosts/FirstSite"
import type { Site } from "../../src/modules/Hosts/Wire"

async function exercise(options: {
  visible?: string[]; busy?: string; fail?: string; denied?: number
  changed?: boolean; running?: boolean; ports?: Partial<Site>
} = {}) {
  const site: Site = {
    id: "1", name: "cold.test", alias: "", root: "/site", cert: "", key: "", useSsl: false,
    httpPort: 18080, httpsPort: 18443, apachePort: 18081, caddyPort: 18082,
    phpBin: "/selected", ...options.ports,
  }
  const events: string[] = []
  const present = (id: string) => !options.visible || options.visible.includes(id)
  function engine(id: string) {
    return {
      initialize: async () => {
        events.push("load " + id)
        return true
      },
      monitor: () => options.busy === id,
      groupControl: async () => {
        events.push("start " + id)
        if (options.fail === id) throw Error(id)
        return true
      },
    }
  }
  const owners = {
    caddy: engine("caddy"), nginx: engine("nginx"), apache: engine("apache"),
    "php-fpm": {
      startupTargets: async () => {
        if (options.fail === "php") throw Error("php")
        return ["/other", "/selected"].map(bin => ({
          kind: "service-version" as const, identity: bin, path: bin, label: "8.4.0", bin,
          state: () => options.running ? "running" as const : "stopped" as const,
          async run() { events.push("start " + bin) },
        }))
      },
    },
  }
  let checks = 0
  const owner: SiteOwner = id => present(id) && !(options.changed && checks === 2) ? owners[id] : undefined
  await startFirstSite(site, present, owner, async () => ++checks !== options.denied,
    error => events.push("error " + (error as Error).message))
  return events.join(",")
}

test("the first installed server wins and the exact selected PHP pool starts independently", async () => {
  expect(await exercise()).toBe("load caddy,start caddy,start /selected")
  expect(await exercise({visible:["nginx","apache"]})).toBe("load nginx,start nginx")
  expect(await exercise({visible:["apache"]})).toBe("load apache,start apache")
  expect(await exercise({visible:["php-fpm"]})).toBe("start /selected")
  expect(await exercise({fail:"caddy"})).toBe("load caddy,start caddy,start /selected,error caddy")
  expect(await exercise({fail:"php"})).toBe("load caddy,error php,start caddy")
})

test("a stale revision, busy owner, hidden service or unsafe port cannot select a fallback", async () => {
  expect(await exercise({denied:1})).toBe("")
  expect(await exercise({denied:2})).toBe("load caddy")
  expect(await exercise({changed:true})).toBe("load caddy")
  expect(await exercise({busy:"caddy", running:true})).toBe("")
  expect(await exercise({ports:{caddyPort:80, caddyHttpsPort:9443, phpBin:null}})).toBe("")
  expect(await exercise({ports:{caddyPort:0, caddyHttpsPort:9443, useSsl:true, phpBin:"/missing"}}))
    .toBe("load caddy,start caddy")
  expect(await exercise({visible:[]})).toBe("")
})
