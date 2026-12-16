import { cleanup, effect, untracked } from "nsh"
import type { AppModules } from "../core/AppModules"
import { loadSettings } from "../store/Preferences"
import { fail } from "../core/Notification"
import type { TerminalSessions } from "../components/Terminal/Sessions"

export function bootstrap(modules: AppModules, sessions: TerminalSessions) {
  let alive = true
  let sessionsActive = false
  const ready = () => !modules.visibility || modules.visibility.state() === "ready"
  // Autostarted listeners can require approval even during visibility recovery.
  for (const module of modules.all()) module.prewarm?.()
  void modules.visibility?.load()
  void loadSettings(() => alive).catch(fail)
  effect(() => {
    if (!ready()) return
    if (!sessionsActive) {
      sessions.activate()
      sessionsActive = true
    }
    const selected = modules.selected()
    untracked(() => { void Promise.resolve(selected?.initialize?.()).catch(fail) })
  })
  effect(() => {
    // Once active, already owned services and sessions must still be observed during a preference reload.
    const watched = modules.all().filter((module) => module.monitor?.())
    const terminal = (ready() || sessionsActive) && sessions.needsObservation()
    if (!watched.length && !terminal) return
    const clock = setInterval(() => {
      for (const module of watched) module.tick?.()
      if (terminal) sessions.tick()
    }, 1500)
    return () => clearInterval(clock)
  })
  cleanup(() => {
    alive = false
    modules.visibility?.dispose()
    sessions.dispose()
    for (const module of modules.all()) module.dispose?.()
  })
}
