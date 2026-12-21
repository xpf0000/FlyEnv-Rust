import {openUrl, signal} from "nsh"
import {BackendError} from "../bridge"
import {fail, pendingNotice} from "./Notification"
import {t} from "../lang/index"

interface Panel {
  open(): Promise<{url:string}>
  status(): Promise<{phase:string}>
}

export class WebPanel {
  readonly opening = signal(false)
  private generation = 0
  private pendingStatus = false
  private dismiss?: () => void

  constructor(private panel: Panel, private current: () => boolean,
    private messages: string, private accepts: (url: string) => boolean, private browse = openUrl,
    private feedback = { pending: pendingNotice, error: fail }) {}

  open = async () => {
    if (this.opening() || !this.current()) return
    const generation = ++this.generation
    this.opening.set(true)
    try {
      const { url } = await this.panel.open()
      if (!this.current() || generation !== this.generation) return
      if (!this.accepts(url)) throw new Error(t(this.messages + ".invalidPanel"))
      try {
        if (!(await this.browse(url)).opened) throw new Error()
      } catch {
        throw new Error(t(this.messages + ".browserError"))
      }
    } catch (cause) {
      if (this.current() && generation === this.generation) {
        if (cause instanceof BackendError && cause.code === "nodeSelection") this.feedback.error(t(this.messages + ".selectNode"))
        else this.feedback.error(cause)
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
        this.dismiss = this.feedback.pending(this.messages + ".installingPanel")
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
