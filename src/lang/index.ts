import { signal } from "nsh"
import { commonMessages } from "./common"

export type Locale = "en" | "zh-CN"
export type Message = readonly [string, string?]
export type Dictionary = Readonly<Record<string, Message>>
type Params = Record<string, string | number>

export const locale = signal<Locale>("en")
export const localeOptions = [
  { value: "en", title: "English" },
  { value: "zh-CN", title: "简体中文" },
]

const common = new Map<string, Message>(Object.entries(commonMessages))
const scopes = signal(new Map<string, ReadonlyMap<string, Message>>())
const aliases = new Map<string, string>()

export function registerMessages(
  namespace: string,
  messages: Dictionary,
  legacyKeys: readonly string[] = [],
) {
  for (const key of legacyKeys) aliases.set(key, namespace)
  const next = new Map(scopes())
  next.set(namespace, new Map(Object.entries(messages)))
  scopes.set(next)
}

export function t(key: string, params: Params = {}): string {
  const dictionaries = scopes()
  const separator = key.indexOf(".")
  const scope = separator < 0 ? aliases.get(key) : key.slice(0, separator)
  const name = separator < 0 ? key : key.slice(separator + 1)
  const entry = (scope && dictionaries.get(scope)?.get(name)) || common.get(key) || common.get(name)
  const text = entry?.[locale() === "zh-CN" ? 1 : 0] || entry?.[0] || key
  return text.replace(/\{(\w+)\}/g, (original, name: string) => String(params[name] ?? original))
}
