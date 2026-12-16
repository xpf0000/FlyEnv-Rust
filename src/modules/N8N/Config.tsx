import { cleanup, effect, reduceMotion, Scroll, signal, Text, untracked, View, windowSize } from "nsh"
import type { ConfigFile, Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { Action, Check, confirm, Field, Glyph, outline, Tip } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { ConfigDocument, resetDatabase } from "./ConfigState"
import type { Operations } from "./Wire"

registerMessages("n8nConfig", {
  N8N_PORT: ["Port for the n8n web interface (default: 5678)", "n8n Web界面端口（默认: 5678）"],
  N8N_HOST: ["Host name or IP address for the n8n web interface (default: localhost)", "n8n Web界面主机名或IP地址（默认: localhost）"],
  N8N_PROTOCOL: ["Protocol: http or https (default: http)", "协议：http 或 https（默认: http）"],
  N8N_PATH: ["URL path for the n8n web interface (default: /)", "n8n Web界面URL路径（默认: /）"],
  DB_TYPE: ["Database type: sqlite, postgresdb, mysqldb, mariadb (default: sqlite)", "数据库类型：sqlite、postgresdb、mysqldb、mariadb（默认: sqlite）"],
  N8N_USER_FOLDER: ["Custom directory where n8n stores user data (default: ~/.n8n)", "n8n 存储用户数据的自定义目录（默认: ~/.n8n）"],
  ownerResetTitle: ["Reset Owner Account", "重置所有者账户"],
  ownerResetBtn: ["Reset & Re-apply Credentials", "重置并重新应用凭据"],
  ownerResetFailed: ["Reset failed. Stop n8n first and ensure the data folder is accessible.", "重置失败，请先停止 n8n 并确保数据目录可访问。"],
  N8N_ENCRYPTION_KEY: ["Key used to encrypt credentials in the database", "用于加密数据库中凭据的密钥"],
  WEBHOOK_URL: ["Public URL for webhooks (e.g. https://yourdomain.com/)", "Webhook公共URL（例如：https://yourdomain.com/）"],
  N8N_LOG_LEVEL: ["Log level: error, warn, info, verbose, debug (default: info)", "日志级别：error、warn、info、verbose、debug（默认: info）"],
  N8N_LOG_OUTPUT: ["Log output: console, file, or both (default: console)", "日志输出：console、file或两者（默认: console）"],
  EXECUTIONS_PROCESS: ["Process mode: main or own (default: main)", "执行进程模式：main 或 own（默认: main）"],
  EXECUTIONS_MODE: ["Execution mode: regular or queue (default: regular)", "执行模式：regular 或 queue（默认: regular）"],
  N8N_METRICS: ["Enable metrics endpoint at /metrics (true/false)", "启用 /metrics 端点（true/false）"],
  ownerResetTip: [
    "Deletes the entire SQLite database, including users, workflows and credentials. Restart n8n to apply the new owner settings.",
    "将删除整个 SQLite 数据库，包括用户、工作流和凭据。重启 n8n 后应用新的所有者设置。",
  ],
  ownerResetConfirm: [
    "Delete the entire n8n database and legacy user management file in this directory? All users, workflows and credentials in the database will be lost.\n\n{path}",
    "确认删除以下目录中的整个 n8n 数据库和旧版用户管理文件？数据库中的所有用户、工作流和凭据都将丢失。\n\n{path}",
  ],
  ownerResetSuccess: [
    "Database reset. Restart n8n to apply the new owner settings.",
    "数据库已重置。请重启 n8n 以应用新的所有者设置。",
  ],
})

const label = (key: string) => t("n8nConfig." + key)
const file = "n8n.env"

export function createConfig(current: () => boolean,
  save?: (text: string, revision: string) => Promise<ConfigFile>) {
  const client = new ModuleClient<Installation, Operations>("n8n")
  const tools = client.configToolsFor(file)
  const reload = signal(false)
  const resetting = signal(false)
  let disposed = false
  const alive = () => !disposed && current()
  const document = new ConfigDocument({
    read: async () => {
      reload.set(false)
      return client.readConfig(file)
    },
    save: save ?? client.saveConfig,
    discard: () => confirm(t("reload"), t("discard")),
    saved: () => { if (alive()) notify("success") },
    fail: error => {
      reload.set(true)
      if (alive()) fail(error)
    },
  })
  const exchange = {
    ...tools,
    exportFile(name: string) {
      document.flush()
      return tools.exportFile(name, document.draft())
    },
  }
  const busy = () => document.loading() || document.saving() || resetting()

  function Common(p: { setValid(valid: boolean): void }) {
    let mounted = true
    const width = signal(0)
    const cardWidth = () => {
      const w = windowSize().width
      const columns = w >= 1536 ? 5 : w >= 1280 ? 4 : w >= 1024 ? 3 : 2
      return Math.max(1, Math.floor((width() - 16 * (columns - 1)) / columns))
    }
    effect(() => {
      document.draft()
      document.editSession()
      untracked(() => document.sync())
    })
    cleanup(() => {
      mounted = false
      document.flush()
    })
    async function reset() {
      if (busy() || !alive() || !mounted) return
      resetting.set(true)
      try {
        const done = await resetDatabase({
          active: () => alive() && mounted,
          target: () => client.specific("resetOwnerTarget", {}),
          confirm: path => confirm(label("ownerResetTitle"), t("n8nConfig.ownerResetConfirm", { path })),
          remove: target => client.specific("resetOwnerDB", { target, confirmed: true }),
        })
        if (done && alive()) notify("n8nConfig.ownerResetSuccess")
      } catch (error) {
        if (alive()) fail(error, "n8nConfig.ownerResetFailed")
      } finally {
        resetting.set(false)
      }
    }
    return <View class="m-2 flex-1 min-h-0">
      <Scroll testID="n8n-common" class="flex-1 m-4">
        <View class="flex-row flex-wrap gap-4" onLayout={({ bounds }) => width.set(bounds.size.width)}>
          <Each of={document.rows()} key={row => row.name}>{row => {
            const key = row().name
            const disabled = () => !row().enabled || busy()
            function edit(change: { enabled?: boolean; value?: string }) {
              if (busy()) return
              // Also invalidate any pending file picker before the 500ms flush.
              p.setValid(true)
              document.update(key, change)
            }
            return <View class={outline + " min-w-0 shadow-md"} style={{ width: cardWidth() }}>
              <View class="flex-row items-center justify-between gap-2 px-3 h-[61px] border-b border-border">
                <Check compact label={key} checked={row().enabled} disabled={busy()}
                  onChange={enabled => edit({ enabled })} />
                <View focusable accessibilityLabel={label(key)} class="opacity-70"
                  tooltip={<Tip fileTool text={label(key)} />}><Glyph name="Question" size={15} /></View>
              </View>
              <View class="p-5">
                <View class={"h-8 flex-row rounded-md" + (disabled() ? " bg-dropdown-focus" : "")}>
                  <Field id={"common-" + key} label={key} placeholder="" value={row().value}
                    disabled={disabled()} onChange={value => edit({ value })} />
                </View>
              </View>
            </View>
          }}</Each>
        </View>
        <View class="mt-6 px-1">
          <View class="h-px mb-6 bg-border justify-center">
            <Text class="self-start ml-5 px-5 bg-card text-sm text-foreground font-medium shrink-0">
              {label("ownerResetTitle")}
            </Text>
          </View>
          <View class="flex-row items-center gap-4">
            <View class="shrink-0 flex-row items-center gap-1">
              <If when={resetting()}>
                <View class={reduceMotion() ? "" : "animate-spin"}><Glyph name="Loading" size={15} /></View>
              </If>
              <Action id="n8n-reset-owner" tone="destructive" label={label("ownerResetBtn")}
                disabled={busy()} onPress={() => void reset()} />
            </View>
            <Text class="text-sm text-disabled flex-1 leading-5">{label("ownerResetTip")}</Text>
          </View>
        </View>
      </Scroll>
    </View>
  }

  function page() {
    if (document.file() && !document.dirty() && !busy()) void document.load()
    return <Configuration editorId="n8n-config-editor" fileCard language="ini"
      document={document} tools={exchange} reloadNeeded={reload} commonPending={resetting}
      common={setValid => <Common setValid={setValid} />} />
  }

  return {
    page, dirty: document.dirty,
    inUse: () => busy() || document.pending(),
    externalChange() {
      if (!alive() || (!document.file() && !document.loading())) return
      if (busy() || document.dirty()) reload.set(true)
      else void document.load()
    },
    dispose() { disposed = true; document.cancel() },
  }
}
