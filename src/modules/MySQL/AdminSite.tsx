import { Dialog, Progress } from "nsh/base"
import { openUrl, signal, Text, View } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Action } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("mysqlSite", {
  install: ["Download verified phpMyAdmin 5.2.3 and create phpmyadmin.test with PHP {version} on port 8080? System hosts and DNS will sync according to your site settings.",
    "下载并校验 phpMyAdmin 5.2.3，使用 PHP {version} 在 8080 端口创建 phpmyadmin.test？系统 hosts 和 DNS 将按站点设置同步。"],
  php: ["Install PHP before creating the phpMyAdmin site.", "请先安装 PHP 再创建 phpMyAdmin 站点。"],
  running: ["Start this database instance to open phpMyAdmin.", "请先启动该数据库实例再打开 phpMyAdmin。"],
  external: ["This site has its own database settings. Verify its connection before signing in. Open it?", "现有站点使用自己的数据库设置，登录前请核实连接。是否打开？"],
  pending: ["Start the site server and check local resolution for phpmyadmin.test.", "请启动站点服务并检查 phpmyadmin.test 的本地解析。"],
  cancel: ["Cancel phpMyAdmin download", "取消 phpMyAdmin 下载"],
})

export interface SiteOwner {
  lookup(): Promise<{revision: string; exists: boolean; root?: string; url?: string}>
  php(): Promise<Installation[]>
  create(root: string, revision: string, phpBin: string): Promise<string | undefined>
}

export function adminSite(sites: SiteOwner, current: () => boolean, family: "mysql" | "mariadb" = "mysql",
  client = new ModuleClient<Installation, Operations>(family)) {
  const busy = signal(false), percent = signal<number | undefined>(undefined)
  const message = signal(""), done = signal(false), committing = signal(false)
  const warning = signal<string | undefined>(undefined)
  let answer: ((accept: boolean) => void) | undefined
  let cancelled = false
  const prompt = (text: string) => new Promise<boolean>(resolve => {
    answer = resolve
    message.set(text)
  })
  const cancel = () => {
    if (committing()) return
    if (answer) answer(false)
    else {
      cancelled = true
      void client.specific("adminSiteCancel", {}).catch(fail)
    }
  }
  const dialog = () => <If when={!!message()}>
    <Dialog open testID="mysql-admin-dialog" accessibilityLabel="phpMyAdmin"
      onOpenChange={({open}) => { if (!open) cancel() }} closeOnEscape={!committing()}
      closeOnBackdropPress={false} class="mx-auto my-auto rounded bg-form-surface p-5 shadow-lg gap-4"
      backdropClass="bg-black/50" style={{width: 500}}>
      <Text class="text-lg text-foreground">phpMyAdmin</Text>
      <If when={percent() !== undefined} else={<Text class="text-sm text-foreground">{message()}</Text>}>
        <View class="gap-3 p-4">
          <Text class="text-center text-foreground">{percent()}%</Text>
          <Progress value={percent() ?? 0} accessibilityLabel="phpMyAdmin"
            trackClass="h-1.5 rounded-full bg-border" indicatorClass="h-full rounded-full bg-primary" />
          <If when={done() && !!warning()}>
            <Text testID="mysql-site-warning" accessibilityLiveRegion="polite" class="text-sm text-destructive">{warning()}</Text>
          </If>
        </View>
      </If>
      <View class="flex-row justify-end gap-3">
        <If when={!done()}><Action id="mysql-admin-cancel" disabled={committing()} label={t("cancel")} onPress={cancel} /></If>
        <Action id="mysql-admin-confirm" primary label={t("confirm")} disabled={percent() !== undefined && !done()}
          onPress={() => { const resolve = answer; answer = undefined; resolve?.(true) }} />
      </View>
    </Dialog>
  </If>
  async function open(target?: {bin: string; generation: number}) {
    if (busy()) return
    busy.set(true)
    cancelled = false
    try {
      let site = await sites.lookup()
      if (!current()) return
      if (!site.exists) {
        const php = (await sites.php()).find(item => item.version && item.bin)
        if (!php) throw new Error(t("mysqlSite.php"))
        if (!current() || !await prompt(t("mysqlSite.install", { version: php.version })) || !current()) return
        percent.set(0)
        let result = await client.specific("adminSiteInstall", {})
        while (current() && !result.root) {
          if (result.state === "cancelled") return
          if (result.error || !["downloading", "verifying", "installing"].includes(result.state))
            throw new Error(result.error || t("operationFailed"))
          percent.set(Math.round(result.percent ?? 0))
          await new Promise<void>(resolve => setTimeout(resolve, 300))
          result = await client.specific("adminSiteStatus", {})
        }
        if (!current() || !result.root || cancelled) return
        committing.set(true)
        warning.set(await sites.create(result.root, site.revision, php.bin))
        site = await sites.lookup()
        committing.set(false)
        percent.set(100)
        done.set(true)
        if (!current() || !await prompt("phpMyAdmin")) return
      }
      if (!current()) return
      if (!target) throw new Error(t("mysqlSite.running"))
      const installed = await client.specific("adminSiteStatus", {})
      if (installed.root && site.root === installed.root) {
        await client.specific("bindAdminSite", target)
      } else if (!site.url || !await prompt(t("mysqlSite.external"))) return
      if (!current()) return
      if (site.url) await openUrl(site.url)
      else notify("mysqlSite.pending")
    } catch (error) { if (current()) fail(error) }
    finally {
      answer = undefined
      message.set("")
      warning.set(undefined)
      busy.set(false)
      committing.set(false)
      done.set(false)
      percent.set(undefined)
    }
  }
  return { busy, dialog, open: (target?: {bin: string; generation: number}) => void open(target) }
}
