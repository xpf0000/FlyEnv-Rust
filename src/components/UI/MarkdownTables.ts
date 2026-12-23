// NSH 0.8.1 can leave rows without an outer pipe outside the parsed table.
function cells(line: string) {
  const columns = line.trim().split(/(?<!\\)\|/)
  if (columns[0] === "") columns.shift()
  if (columns.at(-1) === "") columns.pop()
  return columns
}

const delimiter = /^:?-+:?$/
const blockStart = /^(?:[ \t]|>|#{1,6}(?:\s|$)|[-+*](?:\s|$)|\d{1,9}[.)](?:\s|$)|\x60{3,}|~{3,}|(?:[-*_][ \t]*){3,}$|\[[^\]]+\]:)/
const fenceStart = /^( {0,3})((?:(?:[-+*]|\d{1,9}[.)]) +)*)(`{3,}|~{3,})(.*)$/

function withOuterPipes(line: string) {
  const row = line.trim()
  const start = row.startsWith("|") ? "" : "| "
  const end = /(?<!\\)\|$/.test(row) ? "" : " |"
  return start + row + end
}

export function normalizeMarkdownTables(markdown: string) {
  if (!markdown.includes("|")) return markdown
  const lines = markdown.replace(/\r\n?/g, "\n").split("\n")
  let fence: { marker: string; listIndent: number } | undefined
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    const marker = line.match(fenceStart)
    if (fence?.listIndent && line.trim() && !line.startsWith(" ".repeat(fence.listIndent))) fence = undefined
    if (fence) {
      const closing = line.slice(fence.listIndent).match(/^ {0,3}(`{3,}|~{3,})[ \t]*$/)?.[1]
      if (closing && closing[0] === fence.marker[0] && closing.length >= fence.marker.length) {
        fence = undefined
      }
      continue
    }
    if (marker) {
      const [, indent, list, opening, info] = marker
      if (opening[0] === "~" || !info.includes("`")) {
        fence = { marker: opening, listIndent: list ? indent.length + list.length : 0 }
      }
      continue
    }
    // Leave raw HTML to the native parser, including blocks that span blank lines.
    if (/^ {0,3}</.test(line)) return markdown
    const divider = lines[i + 1]
    if (!divider || !line.includes("|") || !divider.includes("|") ||
        blockStart.test(line) || /^(?:[ \t]|-\s)/.test(divider)) continue
    const alignment = cells(divider)
    if (!alignment.length || !alignment.every(cell => delimiter.test(cell.trim())) ||
        alignment.length !== cells(line).length) continue

    lines[i] = withOuterPipes(line)
    lines[++i] = withOuterPipes(divider)
    while (i + 1 < lines.length && lines[i + 1].trim() &&
           !blockStart.test(lines[i + 1]) && !lines[i + 1].startsWith("<")) {
      i++
      lines[i] = withOuterPipes(lines[i])
    }
  }
  return lines.join("\n")
}
