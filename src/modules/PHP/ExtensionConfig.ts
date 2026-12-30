import type { ExtensionPackage } from "./Wire"

export function directive(row: ExtensionPackage, directory?: string) {
  const library = directory ? `"${directory}/${row.soname}"` : row.soname
  return (row.zend ? "zend_extension=" : "extension=") + library
}

export function xdebugTemplate(row: ExtensionPackage, outputDir: string) {
  if (!row.zend || row.soname !== "xdebug.so") throw Error("Expected Xdebug")
  return `zend_extension = "${row.soname}"
;[FlyEnv-xdebug-ini-begin]
[xdebug]
xdebug.idekey = "PHPSTORM"
xdebug.client_host = localhost
xdebug.client_port = 9003
xdebug.mode = debug
xdebug.profiler_append = 0
xdebug.profiler_output_name = cachegrind.out.%p
xdebug.start_with_request = yes
xdebug.trigger_value=StartProfileForMe
xdebug.output_dir = "${outputDir}"
;[FlyEnv-xdebug-ini-end]`
}

// Keep offsets in the original text so removing a loader leaves other settings intact.
export function extensionIni(text: string) {
  const bom = text.startsWith("\uFEFF") ? 1 : 0
  const loaders = new Map<string, { start: number; end: number }[]>()
  const redisDeps: { start: number; end: number }[] = []
  const marker = "; FlyEnv phpredis dependency"
  let local = false
  let insert = text.length
  let quote = ""
  for (const match of text.matchAll(/[^\n]+(?:\n|$)/g)) {
    const line = match[0]
    const section = !quote && line.match(/^\s*\[([^\]]+)\]/)
    if (section) {
      local = /^\s*(PATH|HOST)\s*=/i.test(section[1])
      if (local) insert = Math.min(insert, Math.max(bom, match.index))
      continue
    }
    const continuation = !!quote
    let comment = -1
    for (let i = 0; i < line.length; i++) {
      const ch = line[i]
      if (quote) {
        if (ch === "\\") i++
        else if (ch === quote) quote = ""
      } else if (ch === ";") {
        comment = i
        break
      } else if (ch === '"' || ch === "'") quote = ch
    }
    if (local || continuation || quote) continue
    const setting = (comment < 0 ? line : line.slice(0, comment)).trim()
      .match(/^(zend_extension|extension)\s*=\s*(?:"([^"]+)"|'([^']+)'|([^"']+))$/i)
    if (!setting) continue
    const file = (setting[2] ?? setting[3] ?? setting[4]).split("/").at(-1)!.toLowerCase()
    const key = setting[1].toLowerCase() + "=" + file.replace(/\.so$/, "") + ".so"
    if ((key === "extension=igbinary.so" || key === "extension=msgpack.so") &&
      comment >= 0 && line.slice(comment).trimEnd() === marker) {
      redisDeps.push({ start: Math.max(bom, match.index), end: match.index + line.length })
    }
    const spans = loaders.get(key) ?? []
    spans.push({ start: Math.max(bom, match.index), end: match.index + (comment < 0 ? line.length : comment) })
    loaders.set(key, spans)
  }
  return {
    enabled: (row: ExtensionPackage) => loaders.has(directive(row).toLowerCase()),
    toggle(row: ExtensionPackage, brewDirectory?: string) {
      const line = directive(row)
      const spans = loaders.get(line.toLowerCase())
      if (spans) {
        const remove = row.name === "phpredis" && row.soname === "redis.so"
          ? [...spans, ...redisDeps].sort((a, b) => a.start - b.start) : spans
        return remove.reduceRight((s, span) => s.slice(0, span.start) + s.slice(span.end), text)
      }
      // Homebrew's php-config can point to pecl while the private ini defaults to lib/php.
      if (brewDirectory !== undefined &&
        (!brewDirectory.startsWith("/") || /["\\$\x00-\x1f]/.test(brewDirectory))) return undefined
      const loader = directive(row, brewDirectory)
      // Older Xdebug installers used extension= instead of zend_extension=.
      const legacy = row.zend && loaders.get("extension=" + row.soname.toLowerCase())?.[0]
      if (legacy) {
        const at = legacy.start + text.slice(legacy.start).search(/\S/)
        if (brewDirectory) {
          const end = at + text.slice(at, legacy.end).trimEnd().length
          return text.slice(0, at) + loader + text.slice(end)
        }
        return text.slice(0, at) + "zend_" + text.slice(at)
      }
      const before = text.slice(0, insert)
      const eol = text.includes("\r\n") ? "\r\n" : "\n"
      const dependencies = (row.dependencies ?? [])
        .filter(path => !loaders.has("extension=" + path.split("/").at(-1)!.toLowerCase()))
        .map(path => `extension="${path}" ${marker}`)
      const separator = insert > bom && !before.endsWith("\n") ? eol : ""
      return before + separator + [...dependencies, loader].join(eol) + eol + text.slice(insert)
    },
  }
}
