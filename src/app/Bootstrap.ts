import { cleanup, effect, untracked } from "nsh"
import type { AppModules } from "../core/AppModules"
import { loadSettings } from "../store/Preferences"
import { fail } from "../core/Notification"
import type { TerminalSessions } from "../components/Terminal/Sessions"

export interface DesktopStartup {
  canUseData(): boolean
  opened(): void
  settingsLoaded?(): void
}

export function bootstrap(modules: AppModules, sessions: TerminalSessions, startup?: DesktopStartup) {
  let alive = true
  let sessionsActive = false
  const ready = () => !modules.visibility || modules.visibility.state() === "ready"
  let prepared = false
  const prepare = () => {
    if (prepared || !alive) return
    prepared = true
    // Autostarted listeners can require approval even during visibility recovery.
    for (const module of modules.all()) module.prewarm?.()
    void loadSettings(() => alive, fail).then(() => {
      if (alive) startup?.settingsLoaded?.()
    }).catch(fail)
  }
  if (!startup || startup.canUseData()) prepare()
  else effect(() => { if (startup.canUseData()) untracked(prepare) })
  void modules.visibility?.load()
  effect(() => {
    if (!ready()) return
    if (!sessionsActive) {
      sessions.activate()
      sessionsActive = true
      untracked(() => startup?.opened())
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
