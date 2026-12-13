// Order, labels and binary paths follow Nodejs/Config.vue.
const registries = [
  ["npm", "https://registry.npmjs.org/"],
  ["yarn", "https://registry.yarnpkg.com/"],
  ["tencent", "https://mirrors.tencent.com/npm/"],
  ["cnpm", "https://r.cnpmjs.org/"],
  ["taobao", "https://registry.npmmirror.com/"],
  ["npmMirror", "https://skimdb.npmjs.com/registry/"],
  ["huawei", "https://repo.huaweicloud.com/repository/npm/"],
]
const suffixes = {
  registry: "",
  disturl: "-/binary/node/",
  sass_binary_site: "node-sass",
  phantomjs_cdnurl: "phantomjs",
  chromedriver_cdnurl: "-/binary/chromedriver/",
  operadriver_cdnurl: "-/binary/operadriver/",
  electron_mirror: "-/binary/electron/",
  electron_builder_binaries_mirror: "-/binary/electron-builder-binaries/",
}
type Field = keyof typeof suffixes
export const names = Object.keys(suffixes) as Field[]
const fields = <T>(create: (key: Field) => T) =>
  Object.fromEntries(names.map(key => [key, create(key)])) as Record<Field, T>
export const choices = fields(key => registries.map(([title, base]) => ({title, value: base + suffixes[key]})))
export const defaults = fields(key => choices[key][0].value)

// Never treat a comment, scoped registry, credential or unknown key as a mirror.
function parse(line: string) {
  const match = /^([ \t]*([a-z_]+)[ \t]*=)(.*)$/.exec(line)
  if (!match || !Object.hasOwn(suffixes, match[2])) return
  const raw = match[3]
  const start = raw.length - raw.trimStart().length
  const quote = raw[start] === '"' || raw[start] === "'" ? raw[start] : ""
  const comment = quote ? -1 : raw.search(/[ \t][#;]/)
  const end = quote ? raw.indexOf(quote, start + 1) :
    (comment < 0 ? raw : raw.slice(0, comment)).trimEnd().length
  if (end < 0) return
  const begin = Math.min(start + quote.length, end)
  return {key: match[2] as Field, value: raw.slice(begin, end),
    prefix: match[1] + raw.slice(0, begin), tail: raw.slice(end)}
}
export function inspect(text: string) {
  const entries = new Map<Field, {value: string; complex: boolean}>()
  for (const line of text.split(/\r?\n/)) {
    const item = parse(line)
    if (item?.value && !entries.has(item.key)) entries.set(item.key, {value: item.value, complex: false})
  }
  return { entries }
}
export function edit(text: string, name: Field, value: string | null) {
  const newline = text.includes("\r\n") ? "\r\n" : "\n"
  const lines = text.split(/\r?\n/)
  const result: string[] = []
  let found = false
  for (const line of lines) {
    const item = parse(line)
    if (item?.key === name) {
      found = true
      if (value !== null) result.push(item.prefix + value + item.tail)
    } else if (item && name === "registry" && value && choices.registry.some(c => c.value === value)) {
      const previous = registries.find(([, base]) => item.value.startsWith(base))
      result.push(previous ? item.prefix + value + item.value.slice(previous[1].length) + item.tail : line)
    } else result.push(line)
  }
  if (!found && value !== null) {
    const entry = name + "=" + value
    if (!text) return entry
    if (result.at(-1) === "") result.splice(-1, 0, entry)
    else result.push(entry)
  }
  return result.join(newline)
}
