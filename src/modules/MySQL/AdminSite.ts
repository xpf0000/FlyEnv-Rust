import { openUrl, signal } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { confirm } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("mysqlSite", {
  install: ["Download verified phpMyAdmin 5.2.3 and create phpmyadmin.test with PHP {version} on port 8080? System hosts will stay unchanged.",
    "下载并校验 phpMyAdmin 5.2.3，使用 PHP {version} 在 8080 端口创建 phpmyadmin.test？系统 hosts 将保持不变。"],
  php: ["Install PHP before creating the phpMyAdmin site.", "请先安装 PHP 再创建 phpMyAdmin 站点。"],
  running: ["Start this MySQL instance to open phpMyAdmin.", "请先启动该 MySQL 实例再打开 phpMyAdmin。"],
  external: ["This site has its own database settings. Verify its connection before signing in. Open it?", "现有站点使用自己的数据库设置，登录前请核实连接。是否打开？"],
  pending: ["Start the site server and check local resolution for phpmyadmin.test.", "请启动站点服务并检查 phpmyadmin.test 的本地解析。"],
  cancel: ["Cancel phpMyAdmin download", "取消 phpMyAdmin 下载"],
})

export interface SiteOwner {
  lookup(): Promise<{revision: string; exists: boolean; root?: string; url?: string}>
  php(): Promise<Installation[]>
  create(root: string, revision: string, phpBin: string): Promise<void>
}

export function adminSite(sites: SiteOwner, current: () => boolean) {
  const client = new ModuleClient<Installation, Operations>("mysql")
  const busy = signal(false), percent = signal<number | undefined>(undefined)
  async function open(target?: {bin: string; generation: number}) {
    if (busy()) return
    busy.set(true)
    try {
      let site = await sites.lookup()
      if (!current()) return
      if (!site.exists) {
        const php = (await sites.php()).find(item => item.version && item.bin)
        if (!php) throw new Error(t("mysqlSite.php"))
        if (!current() || !await confirm("phpMyAdmin", t("mysqlSite.install", { version: php.version })) || !current()) return
        let result = await client.specific("adminSiteInstall", {})
        while (current() && !result.root) {
          if (result.state === "cancelled") return
          if (result.error || !["downloading", "verifying", "installing"].includes(result.state))
            throw new Error(result.error || t("operationFailed"))
          percent.set(Math.round(result.percent ?? 0))
          await new Promise<void>(resolve => setTimeout(resolve, 300))
          result = await client.specific("adminSiteStatus", {})
        }
        percent.set(undefined)
        if (!current() || !result.root) return
        await sites.create(result.root, site.revision, php.bin)
        site = await sites.lookup()
      }
      if (!current()) return
      if (!target) throw new Error(t("mysqlSite.running"))
      const installed = await client.specific("adminSiteStatus", {})
      if (installed.root && site.root === installed.root) {
        await client.specific("bindAdminSite", target)
      } else if (!site.url || !await confirm("phpMyAdmin", t("mysqlSite.external"))) return
      if (!current()) return
      if (site.url) await openUrl(site.url)
      else notify("mysqlSite.pending")
    } catch (error) { if (current()) fail(error) }
    finally { busy.set(false); percent.set(undefined) }
  }
  return { busy, percent, open: (target?: {bin: string; generation: number}) => void open(target),
    cancel: () => { void client.specific("adminSiteCancel", {}).catch(fail) } }
}
