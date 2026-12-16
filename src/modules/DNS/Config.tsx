import { CommonFields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"

function parse(text: string): Record<string, unknown> | undefined {
  try {
    const value = JSON.parse(text)
    if (value && typeof value === "object" && !Array.isArray(value)) return value
  } catch { /* An unfinished document remains editable in the source tab. */ }
}

function inspect(text: string) {
  const json = parse(text)
  const entries = new Map<"bind", { value: string; complex: boolean }>()
  if (json && Object.prototype.hasOwnProperty.call(json, "bind")) {
    const value = json.bind
    entries.set("bind", { value: typeof value === "string" ? value : "", complex: typeof value !== "string" })
  }
  return { entries, insertion: json ? 0 : -1 }
}

function edit(text: string, name: "bind", value: string | null) {
  const json = parse(text)
  if (!json) return text
  if (value === null) delete json[name]
  else json[name] = value
  return JSON.stringify(json, null, 2)
}

export function Common(p: { document: DocumentController; addresses: string[]; setValid(valid: boolean): void }) {
  return <CommonFields<"bind"> userFile document={p.document} setValid={p.setValid} names={["bind"]}
    defaults={{ bind: "0.0.0.0" }} inspect={inspect} edit={edit} hint={() => "Bind IP Address"}
    choices={{ bind: ["0.0.0.0", ...p.addresses].map(value => ({ value, title: value })) }} />
}
