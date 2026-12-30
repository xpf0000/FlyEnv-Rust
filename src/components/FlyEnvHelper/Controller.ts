import { platform, signal } from "nsh"
import { acknowledge } from "../UI/confirm"
import { BackendError, request } from "../../bridge"
import { briefMessage, formatHelperConnectionError, messageError, messagePending, messageSuccess, showHelperNotice } from "../../core/Notification"
import { nativeTerminalChannel, type TerminalRequest, type TerminalSize } from "../Terminal/Provider"
import { TerminalSession } from "../Terminal/Session"
import type { TerminalRef } from "nsh/base"
import { label } from "./lang"

export interface HelperRuntime {
  os: string
  check(): Promise<boolean>
  install(): Promise<boolean>
  sync(): Promise<unknown>
  terminal: TerminalRequest
  ask?(): Promise<boolean>
  info(message: string): Promise<unknown>
}

export type InstallerDisplay = Pick<TerminalRef, "focus" | "reset" | "write"> & {
  copySelection(output: string): boolean
}

// NSH copies visual rows and trims trailing blanks. XTerm preserves
// explicit spaces and hard breaks. Check each adjacent pair separately:
// an escape sequence in another row must not break a verified wrap.
export function installerSelection(text: string, output: string, cols = 0) {
  if (!text.includes("\n")) return text
  const source = output.replace(/\x1b\[[\d;]*m/g, "").replace(/\r\n/g, "\n")
  const lines = source.split("\n")
  // When several sites match, a plain ASCII line can independently
  // confirm a soft wrap. Don't guess cell widths for tabs or Unicode.
  function wrapsOnGrid(left: string, right: string) {
    if (!Number.isInteger(cols) || cols <= 0) return false
    return lines.some(line => {
      if (line.length <= cols || /[^ -~]/.test(line)) return false
      for (let cut = cols; cut < line.length; cut += cols) {
        if (line.endsWith(left, cut) && line.startsWith(right, cut)) return true
      }
      return false
    })
  }
  function separator(left: string, right: string) {
    if (!left || !right) return "\n"
    const leading = right.search(/[^ ]/)
    if (!left.trim() || leading < 0) {
      // The drag can end on the first blank cell of a continued row.
      // Keep only selected spaces, and never collapse a possible hard break.
      if (!wrapsOnGrid(left, right)) return "\n"
      const hard = lines.some((line, i) => lines[i + 1]?.startsWith(right) &&
        (line.endsWith(left) || line.trimEnd().endsWith(left)))
      return hard ? "\n" : ""
    }
    // A short left fragment (even one letter) can occur many times.
    // Keep an ambiguous separator, even if one match lies on the grid.
    let match: string | undefined
    let repeated = false
    for (let i = source.indexOf(left); i >= 0; i = source.indexOf(left, i + 1)) {
      const start = i + left.length
      let end = start
      while (source[end] === " ") end++
      if (source[end] === "\n") end++
      else end -= leading
      if (end < start || !source.startsWith(right, end)) continue
      if (match !== undefined) {
        if (match || end !== start) return "\n"
        repeated = true
      }
      // Only spaces and a single line break can be restored from the PTY.
      match = source.slice(start, end)
    }
    if (repeated && !wrapsOnGrid(left, right)) return "\n"
    return match ?? "\n"
  }
  const rows = text.split("\n")
  // Repeated terminal output shouldn't rescan the whole scrollback for
  // every occurrence of the same pair. Discard this cache after copying.
  const gaps = new Map<string, string>()
  return rows.map((row, i) => {
    if (!i) return row
    const key = rows[i - 1] + "\n" + row
    let gap = gaps.get(key)
    if (gap === undefined) {
      gap = separator(rows[i - 1], row)
      gaps.set(key, gap)
    }
    return gap + row
  }).join("")
}

let installed: (() => Promise<unknown>) | undefined
export function onHelperInstalled(callback: () => Promise<unknown>) {
  installed = callback
}

const native: HelperRuntime = {
  os: platform.os,
  check: () => request("settings.helperCheck"),
  install: () => request("settings.helperRepair"),
  sync: async () => installed?.(),
  terminal: {
    namespace: "settings", key: "flyenv-helper", title: () => label("helperInstallTitle"),
    channel: nativeTerminalChannel, open: options => request("settings.helperTerminal", options),
  },
  info: description => acknowledge(label("warning"), description, label("confirm")),
}

// Both renderer paths wrap a rejected IPC result in Error before displaying
// the original prefix and unabridged diagnostic.
function reportFailure(key: "helperInstallFailTips" | "hostsSaveFailed", error: unknown) {
  const reason = error instanceof Error ? error.message : String(error)
  showHelperNotice(() => messageError(label(key) + ": " + new Error(reason), ""))
}

function code(error: unknown) { return error instanceof BackendError ? error.code : "" }
function detail(error: unknown) {
  const reason = error instanceof Error ? error.message : String(error)
  return formatHelperConnectionError(reason.trim()).slice(0, 1024)
}

// The application owns both entry points. Pages never own timers, sudo or a PTY.
export function createHelper(runtime: HelperRuntime) {
  const phase = signal<"idle" | "checking" | "asking" | "installing" | "terminal" | "done" | "closing">("idle")
  let session: TerminalSession | undefined
  let opened = false
  const terminalVisible = signal(false)
  let dialog: symbol | undefined
  let display: InstallerDisplay | undefined
  let history = ""
  let pending: Promise<boolean> | undefined
  async function sync() {
    try { await runtime.sync() } catch (error) { reportFailure("hostsSaveFailed", error) }
  }
  function manual() {
    history = ""
    terminalVisible.set(true)
    phase.set("terminal")
  }
  async function fix() {
    if (phase() !== "idle") return
    if (runtime.os === "linux") return manual()
    if (runtime.os !== "macos") return
    phase.set("checking")
    try {
      await runtime.check()
      showHelperNotice(() => briefMessage("helper.flyenvHelperFixSuccess"))
      phase.set("idle")
    } catch (error) {
      if (code(error) === "helper_binary_missing") {
        showHelperNotice(() => briefMessage("helper.helperInstallFailTips", true))
        phase.set("idle")
      } else manual()
    }
  }

  function failure(error: unknown, late = false) {
    const reason = code(error)
    if (["cancelled", "elevation_cancelled", "elevation_uac_cancelled", "helperBusy"].includes(reason)) return
    if (late) {
      if (phase() !== "idle") return
      showHelperNotice(() => messageError(label("helperInstallFailTips"), ""))
    }
    if (runtime.os === "windows" || reason === "elevation_status_timeout" ||
        (runtime.os === "macos" && ["helper_signature_invalid", "helper_version_mismatch", "helper_acl_invalid", "helperChanged"].includes(reason))) {
      const text = label(reason === "elevation_status_timeout" ? "flyenvHelperInstallTimeout"
        : runtime.os === "windows" ? "flyenvHelperInstallFailTips" : "helperInstallFailTips")
      const diagnostic = detail(error)
      void showHelperNotice(() => runtime.info(diagnostic ? text + "\n\n" + diagnostic : text))?.catch(() => {})
    } else manual()
  }

  // AppHelper.startInstallation joins Unix graphical installs. The renderer
  // may stop waiting before the OS answers. Only a live waiter requests the
  // hosts sync, but the global success/failure notice still has an owner.
  let authorization: { result: Promise<boolean>; waiting: boolean } | undefined
  function begin() {
    if (runtime.os === "windows") return runtime.install()
    if (authorization) {
      authorization.waiting = true
      return authorization.result
    }
    const job = { result: runtime.install(), waiting: true }
    authorization = job
    void job.result.then(() => {
      authorization = undefined
      if (!job.waiting) showHelperNotice(() => messageSuccess("helper.helperInstallSuccessTips"))
    }, error => {
      authorization = undefined
      if (!job.waiting) failure(error, true)
    })
    return job.result
  }

  async function install(fromSettings: boolean) {
    phase.set("installing")
    const dismiss = showHelperNotice(() => messagePending("helper.helperInstalling"))
    let timer: ReturnType<typeof setTimeout> | undefined
    try {
      const performed = await Promise.race([begin(), new Promise<never>((_, reject) => {
        // The renderer timeout also supplies its label as the diagnostic.
        timer = setTimeout(() => {
          if (authorization) authorization.waiting = false
          reject(new BackendError("elevation_status_timeout", label("flyenvHelperInstallTimeout")))
        }, 300000)
      })])
      if (runtime.os !== "windows" || (performed && !fromSettings)) {
        showHelperNotice(() => messageSuccess("helper.helperInstallSuccessTips"))
      }
      sync()
      return true
    } catch (error) {
      failure(error)
      return false
    } finally {
      if (timer !== undefined) clearTimeout(timer)
      if (phase() === "installing") phase.set("idle")
      if (dismiss) showHelperNotice(dismiss)
    }
  }
  function repair(fromSettings = false) {
    if (pending) return pending
    if (phase() !== "idle") return Promise.resolve(false)
    pending = install(fromSettings).finally(() => { pending = undefined })
    return pending
  }

  let answer: ((value: boolean) => void) | undefined
  function decide(accepted: boolean) {
    const finish = answer
    answer = undefined
    finish?.(accepted)
  }
  async function need(reason: string) {
    // AppHelper.needInstall only broadcasts while its installation is idle.
    if (phase() !== "idle" || authorization || reason === "helper_binary_missing") return false
    phase.set("asking")
    let accepted: boolean
    try {
      accepted = runtime.ask ? await runtime.ask() : await new Promise<boolean>(resolve => { answer = resolve })
    } catch {
      return false
    } finally {
      phase.set("idle")
    }
    return accepted && await repair()
  }

  async function release() {
    const active = session
    if (!active) return true
    await active.end()
    // Keep the session reachable if the bridge failed to acknowledge close.
    // TerminalSession resumes polling in this case. A second close can retry.
    if (opened) {
      showHelperNotice(() => messageError(active.error(), "helper.helperInstallFailTips"))
      return false
    }
    active.detach()
    if (active === session) session = undefined
    return true
  }
  function clearDisplay() {
    history = ""
    display = undefined
    terminalVisible.set(false)
  }
  async function close() {
    if (phase() !== "done") return
    phase.set("closing")
    if (!await release()) { phase.set("done"); return }
    clearDisplay()
    phase.set("idle")
  }
  // As in FlyEnvHelperSetup.detach(), the dialog can disappear independently
  // of the running job. A replacement terminal inside it is not a dismissal.
  function mountInstallation() {
    const current = Symbol()
    dialog = current
    return () => {
      if (dialog !== current) return
      dialog = undefined
      display = undefined
      if (phase() === "terminal" && !session) {
        // The dialog went away before the first layout. Nothing was launched.
        clearDisplay()
        phase.set("idle")
      } else void close()
    }
  }
  function attach(view: InstallerDisplay, grid?: TerminalSize) {
    if (!dialog || !terminalVisible() || display === view) return
    display = view
    // XTerm.mount restores the cursor after replay, even if a previous
    // progress message hid it. This sequence only goes to the display.
    if (history) view.write(history + "\x1b[?25h")
    if (session) {
      if (grid) session.resize(grid)
      if (session.ready()) view.focus()
      return
    }
    if (phase() !== "terminal") return
    let settled = false
    const finish = async (failure?: { reason: unknown }) => {
      if (settled || session !== active) return
      settled = true
      if (failure) {
        reportFailure("helperInstallFailTips", failure.reason ?? "Helper installation failed")
        if (!await release()) {
          // Keep the unacknowledged PTY for an explicit close retry.
          phase.set("done")
          return
        }
        clearDisplay()
      } else {
        sync()
        showHelperNotice(() => messageSuccess("helper.flyenvHelperFixSuccess"))
      }
      phase.set("done")
      if (!dialog) void close()
    }
    const terminal: TerminalRequest = {
      ...runtime.terminal,
      async open(options) {
        try { return await runtime.terminal.open(options) }
        catch (error) {
          // A lost reply does not prove that the PTY was never started.
          // Reconnect to the fixed installer owner only, without launching.
          if (options.resumeOnly || (error instanceof BackendError &&
              !["native_error", "helperBusy"].includes(error.code))) throw error
          try { return await runtime.terminal.open({ ...options, resumeOnly: true }) }
          catch { throw error }
        }
      },
    }
    const active = new TerminalSession(terminal, {
      opened: () => { opened = true },
      ended: () => { opened = false },
      alreadyClosed: reason => reason instanceof BackendError &&
        reason.code === "terminal" && reason.message === "terminal.session_missing",
      focus: () => display?.focus(),
      reset: () => { history = ""; display?.reset() },
      output: chunk => {
        // One bridge batch can include many PTY writes. Replay the actual
        // control sequences so CR/erase-line cannot discard earlier lines.
        history = (history + chunk).slice(-65536)
        if (/^[\uDC00-\uDFFF]/.test(history)) history = history.slice(1)
        display?.write(chunk)
        display?.focus()
      },
      drained: (_id, status, canceled, post, outputError) => {
        const error = post ?? outputError ?? (canceled || status !== 0
          ? label("terminalExit", { code: status }) : undefined)
        void finish(error === undefined ? undefined : { reason: error })
      },
      disconnected: reason => void finish({ reason }),
    })
    session = active
    if (grid) active.resize(grid)
    void active.attach(false)
  }
  return {
    os: runtime.os, phase, fix, repair, need, close, mountInstallation, attach, decide,
    asking: () => !runtime.ask && phase() === "asking",
    terminalVisible,
    detach(view?: InstallerDisplay) { if (display === view) display = undefined },
    write(data: string, source = display) {
      if (!source || source !== display) return
      if (data === "\x03" && source.copySelection(history)) return
      if (phase() === "terminal") session?.write(data)
    },
    resize(cols: number, rows: number, source = display) {
      if (source === display) session?.resize({ cols, rows })
    },
    visible: () => ["terminal", "done", "closing"].includes(phase()),
    loading: () => ["checking", "installing", "terminal"].includes(phase()),
  }
}
export type HelperController = ReturnType<typeof createHelper>
export const helper = createHelper(native)
