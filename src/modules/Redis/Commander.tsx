import { Image, openUrl, signal } from "nsh"
import { Button } from "nsh/base"
import { BackendError } from "../../bridge"
import { fail, pendingNotice } from "../../core/Notification"
import { button, Tip } from "../../components/UI/index"
import { icon } from "../../components/UI/icons"
import { t } from "../../lang/index"
import type { CommanderOpened, CommanderStatus } from "./Wire"

interface Panel {
  open(): Promise<CommanderOpened>
  status(): Promise<CommanderStatus>
}

export class RedisCommander {
  readonly opening = signal(false)
  private generation = 0
  private pendingStatus = false
  private dismiss?: () => void

  constructor(private panel: Panel, private current: () => boolean, private browse = openUrl) {}

  open = async () => {
    if (this.opening() || !this.current()) return
    const generation = ++this.generation
    this.opening.set(true)
    try {
      const { url } = await this.panel.open()
      if (!this.current() || generation !== this.generation) return
      // Only a bound panel may send an SSO URL. Never pass the token to a notice or history.
      const local = /^http:\/\/127\.0\.0\.1:(\d{4})\/sso\?access_token=[\w-]+\.[\w-]+\.[\w-]+$/.exec(url)
      if (!local || Number(local[1]) < 8081 || Number(local[1]) > 8100)
        throw new Error(t("redis.invalidPanel"))
      try {
        if (!(await this.browse(url)).opened) throw new Error()
      } catch {
        throw new Error(t("redis.browserError"))
      }
    } catch (cause) {
      if (this.current() && generation === this.generation) {
        if (cause instanceof BackendError && cause.code === "nodeSelection") fail(t("redis.selectNode"))
        else fail(cause)
      }
    } finally {
      if (generation === this.generation) {
        this.dismiss?.()
        this.dismiss = undefined
        this.opening.set(false)
      }
    }
  }

  tick = async () => {
    if (!this.opening() || this.pendingStatus || this.dismiss) return
    const generation = this.generation
    this.pendingStatus = true
    try {
      const state = await this.panel.status()
      if (state.phase === "installing" && this.current() && generation === this.generation && this.opening())
        this.dismiss = pendingNotice("redis.installingPanel")
    } catch {
      // The open request owns the terminal error. A failed progress read is retried next tick.
    } finally {
      this.pendingStatus = false
    }
  }

  dispose() {
    this.generation++
    this.dismiss?.()
    this.dismiss = undefined
    this.opening.set(false)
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
