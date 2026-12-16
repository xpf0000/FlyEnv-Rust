// FlyEnv c39c72d MemoryEditor.vue and core/validation.ts. Keep the user's
// original draft for submission. The worker normalizes it before persistence.
import { MEMORY_TYPES, type MemoryDraft, type MemoryView } from "../../shared"
import { editorTimestamp } from "../presentation"

export const sourceKinds = ["user_statement", "tool_result", "document", "agent_inference"] as const
export const bodyLimit = 16 * 1024
export const bytes = (text: string) => new TextEncoder().encode(text).byteLength

export function loadDraft(current: MemoryView | undefined, manualSource: string) {
  return {
    type: current?.type ?? "note",
    title: current?.title ?? "",
    topic: current?.topic ?? "",
    summary: current?.summary ?? "",
    content: current?.content ?? "",
    tags: current?.tags.join(", ") ?? "",
    source: current ? {...current.source} : {kind: sourceKinds[0], agent: "FlyEnv UI", description: manualSource},
    status: current?.status ?? "active",
    pinned: current?.pinned ?? false,
    expires: current?.expires_at ?? "",
    occurred: current?.occurred_at ?? "",
    reason: "",
  }
}
export type Form = ReturnType<typeof loadDraft>

export function draftValue(form: Form): MemoryDraft {
  const source = {...form.source}
  if (source.uri?.trim()) source.uri = source.uri.trim()
  else delete source.uri
  return {
    title: form.title,
    type: form.type,
    summary: form.summary,
    content: form.content,
    status: form.status,
    pinned: form.pinned,
    topic: form.topic.trim() || form.title.trim(),
    tags: form.tags.split(/[,，]/).map(tag => tag.trim()).filter(Boolean),
    expires_at: editorTimestamp(form.expires),
    occurred_at: editorTimestamp(form.occurred),
    source,
  }
}

function text(value: string, limit: number, trim = true) {
  return !!(trim ? value.trim() : value) && !/[\0\ud800-\udfff]/u.test(value) &&
    [...value].length <= limit
}
export function validDraft(value: MemoryDraft) {
  const source = value.source
  return MEMORY_TYPES.includes(value.type) &&
    text(value.title,120) && text(value.topic,160) && text(value.summary,600) &&
    value.tags.length <= 12 && value.tags.every(tag => text(tag,64)) &&
    bytes(value.content) <= bodyLimit && text(value.content,bodyLimit,false) &&
    sourceKinds.includes(source.kind) && text(source.agent,120) && text(source.description,600) &&
    (source.uri === undefined || text(source.uri,2048)) &&
    (source.session_id === undefined || text(source.session_id,128)) &&
    [value.expires_at, value.occurred_at].every(t => t == null ||
      (/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z$/.test(t) && Number.isFinite(Date.parse(t))))
}

// NSH DatePicker consumes a local wall-clock value. Preserve the original
// UTC timestamp, including milliseconds, until the user edits this field.
export function localTime(value: string): string | null {
  if (!value) return null
  const date = new Date(value)
  if (!Number.isFinite(date.getTime())) return null
  return new Date(date.getTime() - date.getTimezoneOffset() * 60000).toISOString().slice(0, 19)
}
