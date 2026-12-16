// FlyEnv c39c72d plugins/kafka/render/store.ts. The Java listing and persistence
// live with the host so sidebar, tray and startup operations see the same map.
import { signal } from "nsh"
import type { Installation } from "../../../bridge"
import type { ModuleClient } from "../../../bridge/ModuleClient"
import { kafkaError } from "./lang"
import { fail } from "../../../core/Notification"
import type { JavaBinding, Operations } from "../Wire"
import { filterKafkaJavaCandidates, type KafkaJavaCandidate } from "./policy"

export type KafkaClient = ModuleClient<Installation, Operations>

export function normalizeKafkaBin(bin: string | null | undefined) {
  const value = (bin ?? "").trim().replaceAll("\\", "/")
  return value.replace(/\/+/g, "/").replace(/\/$/, "")
}

export function createKafkaStore(client: KafkaClient, current: () => boolean, locked: (bin: string) => boolean) {
  const candidates = signal<KafkaJavaCandidate[]>([])
  const bindings = signal<Record<string, JavaBinding>>({})
  const pending = signal(new Set<string>())
  const initialized = signal(false)
  const unavailable = signal(false)
  let queue = Promise.resolve()
  let reading: Promise<void> | undefined
  let forced: Promise<void> | undefined

  // Reconciliation, manual binding and refresh must commit in the order in
  // which they were requested, including after an earlier write failed.
  function enqueue(work: () => Promise<void>) {
    queue = queue.then(async () => {
      if (current()) await work()
    }).catch(error => { if (current()) fail(kafkaError(error)) })
    return queue
  }

  function refresh(force = false): Promise<void> {
    if (forced) return forced
    if (!force && reading) return reading
    const task = enqueue(async () => {
      try {
        const next = await client.specific("javaBindings", force ? { refresh: true } : {})
        if (!current()) return
        const rows = next.candidates.map(row => ({
          bin: row.home + "/bin/java", path: row.home, version: row.version, num: row.major,
        }))
        candidates.set(filterKafkaJavaCandidates(rows))
        bindings.set(Object.fromEntries(Object.entries(next.bindings)
          .map(([bin, value]) => [normalizeKafkaBin(bin), value])))
        initialized.set(true)
        unavailable.set(false)
      } catch (error) {
        if (current()) unavailable.set(true)
        throw error
      }
    }).finally(() => {
      if (reading === task) reading = undefined
      if (forced === task) forced = undefined
    })
    if (force) forced = task
    else reading = task
    return task
  }

  function getBinding(bin: string | undefined) {
    return bindings()[normalizeKafkaBin(bin)]
  }

  function setBinding(bin: string, javaHome: string) {
    if (!current() || locked(bin) || pending().has(bin)) return
    pending.set(new Set(pending()).add(bin))
    return enqueue(async () => {
      if (locked(bin) || !candidates().some(candidate => candidate.path === javaHome)) return
      const value = await client.specific("setJavaBinding", { bin, javaHome })
      if (current()) bindings.update(previous => ({ ...previous, [normalizeKafkaBin(bin)]: value }))
    }).finally(() => {
      const remaining = new Set(pending())
      remaining.delete(bin)
      pending.set(remaining)
    })
  }

  return {
    candidates, getBinding, setBinding, refresh, unavailable, initialized,
    busy: () => pending().size > 0,
    disabled: (bin: string) => locked(bin) || pending().has(bin),
  }
}

export type KafkaStore = ReturnType<typeof createKafkaStore>
