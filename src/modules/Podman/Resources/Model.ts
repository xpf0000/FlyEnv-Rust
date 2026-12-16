import type { Container, Image, Machine } from "../Wire"
import { categories, recipes } from "../Builder/Catalog"

export interface ResourceModel {
  machine(): Machine
  images(): Image[]
  containers(): Container[]
  tags(): Record<string, string[]>
  mirrors(): string[]
  busy(id: string): boolean
  identity(): string
  statusError?(id: string): string | undefined
  action(action: "start" | "stop" | "remove" | "removeImage", id: string): Promise<void>
  info(id: string): Promise<string>
  task(action: string, id: string, value?: string): Promise<void>
  choose(kind: "load" | "save" | "directory" | "compose", suggested?: string): Promise<string | null>
  preview(json: string): Promise<string>
  create(dir: string, json: string): Promise<boolean>
  pending(): { id: string; label: string; action: string; resource?: string }[]
  reopen(id: string): void
}

// image/imageAdd.vue: same source list as Compose, with module keys instead of product names.
export const presets = Object.entries(categories).map(([group, names]) => ({
  group,
  items: names.map((name) => {
    const { service, image } = recipes[name]
    return {
      name: image === "golang" ? image : image === "postgres" ? "postgresql" : service.toLowerCase(),
      image,
    }
  }),
}))

export function versions(image: string, tags: Record<string, string[]>) {
  return [...new Set(["latest", ...(tags[image] ?? [])])].map((tag) => ({
    tag,
    value: image + ":" + tag + (image === "php" ? "-fpm" : ""),
  }))
}
export const pullName = (mirror: string, image: string) =>
  [mirror.trim().replace(/\/+$/, ""), image.trim()].filter(Boolean).join("/")
export const tarName = (item: Container | Image) => (item.names[0] ?? item.id).replace(/[/:]/g, "-") + ".tar"
export function formatBytes(bytes: number) {
  if (bytes === 0) return "0 Bytes"
  const i = Math.floor(Math.log(bytes) / Math.log(1024))
  return (
    Number((bytes / 1024 ** i).toFixed(2)) + " " + ["Bytes", "KB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"][i]
  )
}

export type Pair = { id: number; inside: string; outside: string }
export type Group = "ports" | "volumes" | "env"
export function initialForm() {
  return {
    dir: "",
    name: "",
    image: "",
    command: "",
    args: "",
    ports: [] as Pair[],
    volumes: [] as Pair[],
    env: [] as Pair[],
    networkMode: "bridge",
    networkName: "",
    interactive: false,
    tty: false,
    restart: "no",
  }
}
export type Form = ReturnType<typeof initialForm>

// Tokenize only. Never expand variables or send the field through a shell.
function argv(input: string) {
  const args: string[] = []
  let word = "",
    quote = "",
    present = false
  for (let i = 0; i < input.length; i++) {
    const c = input[i]
    if (!quote && /\s/.test(c)) {
      if (present) args.push(word)
      present = false
      word = ""
      continue
    }
    present = true
    if (c === quote) quote = ""
    else if (!quote && (c === "'" || c === '"')) quote = c
    else if (c === "\\" && quote !== "'" && i + 1 < input.length && (!quote || /["\\]/.test(input[i + 1])))
      word += input[++i]
    else word += c
  }
  if (quote) throw new Error("quotes")
  if (present) args.push(word)
  return args
}

// container/util.ts: the preview and create routes receive the same Compose object.
export function compose(form: Form) {
  const command = [...argv(form.command), ...argv(form.args)]
  const network = form.networkName.trim()
  if (network && form.networkMode !== "bridge") throw new Error("network")
  const service = {
    image: form.image,
    container_name: form.name,
    ports: form.ports.map((row) => row.outside + ":" + row.inside),
    volumes: form.volumes.map((row) => ({
      type: "bind",
      source: row.outside,
      target: row.inside,
      read_only: false,
    })),
    environment: Object.fromEntries(form.env.map((row) => [row.inside, row.outside])),
    ...(network ? { networks: [network] } : { network_mode: form.networkMode }),
    tty: form.tty,
    stdin_open: form.interactive,
    restart: form.restart,
    ...(command.length ? { command } : {}),
  }
  return { services: { [form.name]: service }, ...(network ? { networks: { [network]: { name: network } } } : {}) }
}

export function formatTime(time?: string) {
  if (!time || time.startsWith("0001-01-01")) return "-"
  const date = new Date(time)
  return Number.isFinite(date.getTime()) ? date.toLocaleString() : "-"
}
