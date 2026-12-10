import { Image, openUrl } from "nsh"
import { Button } from "nsh/base"
import { WebPanel } from "../../core/WebPanel"
import { button, Tip } from "../../components/UI/index"
import { icon } from "../../components/UI/icons"
import { t } from "../../lang/index"
import type { CommanderOpened, CommanderStatus } from "./Wire"

interface Panel {
  open(): Promise<CommanderOpened>
  status(): Promise<CommanderStatus>
}

export class RedisCommander extends WebPanel {
  constructor(panel: Panel, current: () => boolean, browse = openUrl) {
    super(panel, current, "redis", url => {
      const local = /^http:\/\/127\.0\.0\.1:(\d{4})\/sso\?access_token=[\w-]+\.[\w-]+\.[\w-]+$/.exec(url)
      return !!local && Number(local[1]) >= 8081 && Number(local[1]) <= 8100
    }, browse)
  }
}

export function CommanderButton(p: { commander: RedisCommander }) {
  const label = () => t(p.commander.opening() ? "redis.openingPanel" : "redis.openPanel")
  return <Button testID="redis-commander-open" accessibilityLabel={label()} tooltip={<Tip text={label()} />}
    class={button + " size-8"} disabled={p.commander.opening()} onPress={() => void p.commander.open()}>
    <Image src={icon(p.commander.opening() ? "icon_refresh" : "http")}
      class="tint-success" style={{width: 20, height: 20}} />
  </Button>
}
