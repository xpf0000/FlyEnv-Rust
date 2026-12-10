import { cleanup, Image, signal } from "nsh"
import { Button } from "nsh/base"
import { request } from "../../bridge"
import { icon } from "../../components/UI/icons"
import { button, Tip } from "../../components/UI/index"
import type { WebPanel } from "../../core/WebPanel"
import { registerMessages, t } from "../../lang/index"

registerMessages("dbgate", {
  ownerChanged: ["The running MongoDB installation changed.", "正在运行的 MongoDB 已变化。"],
  open: ["Open DbGate", "打开 DbGate"],
  opening: ["Opening DbGate…", "正在打开 DbGate…"],
  installingPanel: ["Installing DbGate in the private data directory…", "正在私有数据目录安装 DbGate…"],
  selectNode: ["Select an installed version in NodeJS before opening DbGate.", "请先在 NodeJS 中选择已安装的版本，再打开 DbGate。"],
  invalidPanel: ["DbGate returned an invalid local address.", "DbGate 返回了无效的本机地址。"],
  browserError: ["Could not open DbGate in the browser. Open it again to retry.", "浏览器未能打开 DbGate，请点击重试。"],
})

export function dbGateAddress(url: string) {
  const match = /^http:\/\/flyenv:[A-Za-z0-9_-]{32,128}@127\.0\.0\.1:(\d{4})$/.exec(url)
  return !!match && Number(match[1]) >= 3000 && Number(match[1]) < 3020
}

export function DbGateButton(p: { panel: WebPanel }) {
  const chosen = signal(false), error = signal("")
  let alive = true
  const load = () => { error.set(""); return request<{selected:string}>("nodePreferences.get").then(pref => {
    if (alive) chosen.set(!!pref.selected)
  }).catch(cause => { if (alive) error.set(cause instanceof Error ? cause.message : String(cause)) })
  }
  void load()
  cleanup(() => { alive = false; p.panel.dispose() })
  const label = () => error() || (!chosen() ? t("dbgate.selectNode") : t(p.panel.opening() ? "dbgate.opening" : "dbgate.open"))
  return <Button testID="mongodb-dbgate-open" class={button + " size-8"}
    tooltip={<Tip text={label()} />} accessibilityLabel={label()} disabled={(!chosen() && !error()) || p.panel.opening()}
    onPress={() => { if (error()) void load(); else void p.panel.open() }}>
    <Image src={icon(p.panel.opening() ? "icon_refresh" : "http")} class="tint-success" style={{ width: 20, height: 20 }} />
  </Button>
}
