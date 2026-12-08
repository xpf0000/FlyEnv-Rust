import { cleanup, effect } from "nsh"
import type { AppModules, ModuleDefinition } from "../core/AppModules"
import { request } from "../bridge"
import { applySettings, type Preferences } from "../store/Preferences"
import { fail } from "../core/Notification"
import type { TerminalSessions } from "../components/Terminal/Sessions"

export function bootstrap(modules: AppModules, sessions: TerminalSessions) {
  let alive = true
  sessions.activate()
  void request<Preferences>("settings.get")
    .then((value) => {
      if (alive) applySettings(value)
    })
    .catch(fail)
  let initialized = new Set<ModuleDefinition>()
  effect(() => {
    const next = new Set(modules.all())
    const added = [...next].filter((module) => !initialized.has(module))
    initialized = next
    for (const module of added) module.initialize?.()
  })
  const clock = setInterval(() => {
    for (const module of modules.all()) module.tick?.()
    sessions.tick()
  }, 1500)
  cleanup(() => {
    alive = false
    clearInterval(clock)
    sessions.dispose()
    for (const module of modules.all()) module.dispose?.()
  })
}
