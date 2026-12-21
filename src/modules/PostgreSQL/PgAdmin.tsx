import { Image, openUrl } from "nsh"
import { BackendError } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import { icon } from "../../components/UI/icons"
import { Button } from "nsh/base"
import { Glyph, Tip } from "../../components/UI"
import { messageError, messagePending } from "../../core/Notification"
import { WebPanel } from "../../core/WebPanel"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("postgresql", {
  openPanel: ["Open pgAdmin 4", "打开 pgAdmin 4"],
  openingPanel: ["Opening pgAdmin 4…", "正在打开 pgAdmin 4…"],
  installingPanel: [
    "pgAdmin 4 needs to be installed the first time it runs. This may take a while, so please be patient. The management panel will open automatically when installation is complete.",
    "首次运行需要安装 pgAdmin 4，安装过程可能耗时较久，请耐心等待。安装完成后将自动打开管理面板。",
  ],
  selectPython: ["Install a compatible Python 3.9–3.13 to open pgAdmin.", "请先安装 Python 3.9–3.13 再打开 pgAdmin。"],
  invalidPanel: ["pgAdmin returned an invalid local address.", "pgAdmin 返回了无效的本机地址。"],
  browserError: ["Could not open pgAdmin in the browser. Open it again to retry.", "浏览器未能打开 pgAdmin，请重新打开。"],
})

export function createPgAdmin(client: ModuleClient<Installation, Operations>, current: () => boolean, browse = openUrl) {
  return new WebPanel({
    open: async () => {
      try {
        return await client.specific("pgAdminOpen", {})
      } catch (cause) {
        if (cause instanceof BackendError && ["python", "pythonVersion"].includes(cause.code)) {
          throw new Error(t("postgresql.selectPython"))
        }
        throw cause
      }
    },
    status: () => client.specific("pgAdminStatus", {}),
  }, current, "postgresql", url => {
    const m = /^http:\/\/127\.0\.0\.1:(\d{4})$/.exec(url)
    return !!m && Number(m[1]) >= 5050 && Number(m[1]) <= 5070
  }, browse, { pending: messagePending, error: messageError })
}

export function PgAdminButton(p: {panel: ReturnType<typeof createPgAdmin>}) {
  const label = () => t(p.panel.opening() ? "postgresql.openingPanel" : "postgresql.openPanel")
  return <Button testID="postgresql-pgadmin-open" class="group ml-[10px] size-8 items-center justify-center"
    accessibilityLabel={label()} tooltip={<Tip text={label()} />}
    disabled={p.panel.opening()} onPress={() => void p.panel.open()}>
    <If when={p.panel.opening()} else={<Glyph name="http" success size={20} />}>
      <Image src={icon("icon_refresh")} class="size-5 animate-spin tint-success" />
    </If>
  </Button>
}
