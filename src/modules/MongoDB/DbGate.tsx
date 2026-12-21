import { cleanup, Image, openUrl, signal } from "nsh"
import { Button } from "nsh/base"
import { icon } from "../../components/UI/icons"
import { Glyph, Tip } from "../../components/UI/index"
import { WebPanel } from "../../core/WebPanel"
import { registerMessages, t } from "../../lang/index"

import { messageError, messagePending } from "../../core/Notification"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import type { Operations } from "./Wire"

registerMessages("dbgate", {
  ownerChanged: ["The running MongoDB installation changed.", "正在运行的 MongoDB 已变化。"],
  open: ["Open DbGate", "打开 DbGate"],
  opening: ["Opening DbGate…", "正在打开 DbGate…"],
  installingPanel: ["DbGate needs to be installed the first time it runs. The management panel will open automatically when installation is complete.", "首次运行需要安装 DbGate，安装过程可能耗时较久，请耐心等待。安装完成后将自动打开管理面板。"],
  selectNode: ["DbGate requires NodeJS. Please install and select a compatible version in the NodeJS module first.", "DbGate 需要 NodeJS，请先在 NodeJS 模块中安装并选择兼容的版本。"],
  invalidPanel: ["DbGate returned an invalid local address.", "DbGate 返回了无效的本机地址。"],
  browserError: ["Could not open DbGate in the browser. Open it again to retry.", "浏览器未能打开 DbGate，请点击重试。"],
})

export function dbGateAddress(url: string) {
  const match = /^http:\/\/flyenv:[A-Za-z0-9_-]{32,128}@127\.0\.0\.1:(\d{4})$/.exec(url)
  return !!match && Number(match[1]) >= 3000 && Number(match[1]) < 3020
}

export function createDbGate(client: ModuleClient<Installation, Operations>, current: () => boolean,
  pid: () => number | null | undefined, browse = openUrl) {
  return new WebPanel({
    open: async () => {
      const previous = pid()
      const result = await client.specific("dbGateOpen", {})
      const status = await client.status()
      if (!previous || status.state !== "running" || status.pid !== previous)
        throw new Error(t("dbgate.ownerChanged"))
      return result
    },
    status: () => client.specific("dbGateStatus", {}),
  }, current, "dbgate", dbGateAddress, browse, {pending: messagePending, error: messageError})
}

export function DbGateButton(p: { panel: WebPanel; resolveNode(current: () => boolean): Promise<boolean> }) {
  const chosen = signal<boolean | undefined>(undefined), error = signal("")
  let alive = true
  const load = async () => {
    error.set("")
    chosen.set(undefined)
    try {
      const available = await p.resolveNode(() => alive)
      if (alive) chosen.set(available)
    } catch (cause) {
      if (alive) error.set(cause instanceof Error ? cause.message : String(cause))
    }
  }
  void load()
  cleanup(() => { alive = false })
  const label = () => p.panel.opening() ? t("dbgate.opening") : error() ||
    (chosen() === undefined ? t("loading") : t(chosen() ? "dbgate.open" : "dbgate.selectNode"))
  return <Button testID="mongodb-dbgate-open" class="group ml-[10px] size-8 items-center justify-center"
    tooltip={<Tip text={label()} />} accessibilityLabel={label()} disabled={(!chosen() && !error()) || p.panel.opening()}
    onPress={() => { if (error()) void load(); else void p.panel.open() }}>
    <If when={p.panel.opening()} else={<Glyph name="http" success size={20} />}>
      <Image src={icon("icon_refresh")} class="size-5 animate-spin tint-success" />
    </If>
  </Button>
}
