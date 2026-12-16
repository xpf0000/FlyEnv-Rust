// FlyEnv c39c72d plugins/kafka/render/Topics.vue. The module owns the IPC
// flights; each mount observes one immutable version and Java binding.
import { signal } from "nsh"
import { fail, notify } from "../../../core/Notification"
import { t } from "../../../lang"
import type { TopicTarget } from "../Wire"
import { kafkaError, KafkaT } from "./lang"
import type { KafkaClient } from "./store"

type Operation = "list" | "create" | "delete"
type Selection = { args: TopicTarget; key: string }

export function createTopics(client: KafkaClient, current: () => boolean) {
  const names = signal<string[]>([])
  const operation = signal<Operation>()
  const error = signal("")
  const creating = signal(false)
  const deleting = signal("")
  const pending = signal(new Map<string, Promise<void>>())
  // Java can change while the command is running. A different Java home
  // reaches the same broker for a given Kafka installation.
  const uncertain = new Set<string>()
  const unconfirmed = signal(false)
  let selection: Selection | undefined

  const live = (owner: Selection) => current() && owner === selection
  function close() {
    creating.set(false)
    deleting.set("")
    error.set("")
  }

  async function run(owner: Selection, kind: Operation, name = "", partitions = 1) {
    if (!live(owner) || pending().has(owner.key)) return
    const { args, key } = owner
    operation.set(kind)
    error.set("")
    const work = async () => {
      if (!live(owner)) return
      try {
        if (kind === "list") {
          const rows = await client.specific("fetchTopics", args)
          if (live(owner)) {
            names.set(rows.map(row => row.trim()).filter(Boolean).sort((a, b) => a.localeCompare(b)))
            uncertain.delete(key)
            unconfirmed.set(false)
          }
          return
        }
        const ok = kind === "create"
          ? await client.specific("createTopic", { ...args, name, partitions })
          : await client.specific("deleteTopic", { ...args, name })
        if (!live(owner)) return
        if (!ok) throw new Error(t("operationFailed"))
        if (kind === "delete") names.update(rows => rows.filter(item => item !== name))
        close()
        notify("success")
      } catch (cause) {
        const failure = kafkaError(cause)
        if (kind !== "list" && current() && failure instanceof Error &&
          "code" in failure && failure.code === "topicTimeout") {
          uncertain.add(key)
          if (!live(owner)) return
          close()
          unconfirmed.set(true)
          fail(failure)
          return true
        }
        if (live(owner)) {
          if (kind === "create" && creating()) error.set(failure instanceof Error ? failure.message : String(failure))
          else fail(failure)
        }
        return
      } finally {
        if (live(owner)) operation.set(undefined)
      }
      return true
    }
    // Release the mutation before refreshing. A failed refresh cannot cause
    // another create/delete, and a reattached view never repeats the mutation.
    let reload = false
    const task = Promise.resolve().then(work).then(done => { reload = !!done }).finally(() => {
      const remaining = new Map(pending())
      remaining.delete(key)
      pending.set(remaining)
    })
    pending.set(new Map(pending()).set(key, task))
    await task
    if (reload && live(owner)) await run(owner, "list")
  }

  function select(args?: TopicTarget) {
    close()
    names.set([])
    operation.set(undefined)
    const owner = args ? { args, key: args.bin } : undefined
    selection = owner
    unconfirmed.set(!!owner && uncertain.has(owner.key))
    if (!owner) return
    const existing = pending().get(owner.key)
    operation.set("list")
    void Promise.resolve(existing).then(() => {
      if (!live(owner)) return
      unconfirmed.set(uncertain.has(owner.key))
      return run(owner, "list")
    })
    return () => { if (selection === owner) selection = undefined }
  }

  function create(input: string, partitions: number) {
    if (!selection || unconfirmed() || !creating() || operation()) return
    const name = input.trim()
    if (!name) return error.set(KafkaT("topicNameRequired"))
    if (!/^[a-zA-Z0-9._-]{1,200}$/.test(name)) return error.set(KafkaT("invalidTopicName", { topic: name }))
    if (!Number.isInteger(partitions) || partitions < 1 || partitions > 100)
      return error.set(KafkaT("invalidTopicPartitions", { partitions }))
    return run(selection, "create", name, partitions)
  }

  function remove() {
    const name = deleting()
    if (!selection || unconfirmed() || !name || operation() || !names().includes(name)) return
    close()
    return run(selection, "delete", name)
  }

  return {
    names, operation, error, unconfirmed, creating, deleting, close, create, remove, select,
    busy: () => pending().size > 0,
    refresh: () => selection && run(selection, "list"),
  }
}

export type TopicsController = ReturnType<typeof createTopics>
