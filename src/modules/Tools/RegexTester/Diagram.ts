import { token, type CanvasRenderingContext2D as Context } from "nsh"
import { parse, type Node } from "./randexp"

// Each subexpression joins its neighbours halfway up its left and right edges.
type Box = { width: number; height: number; paint: (ctx: Context, x: number, y: number) => void }

function line(c: Context, x: number, y: number, end: number, bottom = y) {
  c.beginPath()
  c.moveTo(x, y)
  c.lineTo(end, bottom)
  c.stroke()
}

const char = (n: number) => JSON.stringify(String.fromCharCode(n)).slice(1, -1)
// Compare the complete token structure. Joining characters first would turn
// the three literals in [0\-9] into the range [0-9].
const shorthand = new Map<string, string>()
for (const code of ["d", "D", "s", "S", "w", "W", "."]) {
  const source = code === "." ? code : "\\" + code
  shorthand.set(JSON.stringify(parse(source).stack?.[0]), source)
}
const classChar = (n: number) => [45, 93, 94].includes(n) ? "\\" + char(n) : char(n)
function classPart(node: Node): string {
  if (node.type === 7) return classChar(node.value)
  if (node.type === 4) return classChar(node.from) + "-" + classChar(node.to)
  return shorthand.get(JSON.stringify(node)) ?? label(node)
}

function label(node: Node): string {
  switch (node.type) {
    case 2: return ({ "^": "Start of line", "$": "End of line", b: "word boundary", B: "non-word boundary" } as Record<string, string>)[node.value]
    case 3: {
      const code = shorthand.get(JSON.stringify(node))
      if (code === ".") return "any character"
      if (code) {
        const name = code.toLowerCase() === "\\d" ? "digit" : code.toLowerCase() === "\\w" ? "word" : "whitespace"
        return node.not ? "non-" + name : name
      }
      return "[" + (node.not ? "^" : "") + node.set.map(classPart).join("") + "]"
    }
    case 4: return char(node.from) + "-" + char(node.to)
    case 6: return "Back reference #" + node.value
    case 7: return char(node.value)
    default: return ""
  }
}

function atom(text: string): Box {
  const width = 16 + text.length * 8
  return { width, height: 30, paint(c, x, y) {
    c.fillStyle = token("success-label")
    c.globalAlpha = 0.18
    c.fillRect(x, y - 15, width, 30)
    c.globalAlpha = 1
    c.fillStyle = token("foreground")
    c.fillText(text, x + 8, y, width - 12)
  } }
}

function sequence(items: Box[]): Box {
  const width = items.reduce((sum, item) => sum + item.width + 12, 0) - 12
  return { width: Math.max(12, width), height: Math.max(30, ...items.map(i => i.height)), paint(c, x, y) {
    if (!items.length) line(c, x, y, x + 12)
    for (const [i, item] of items.entries()) {
      if (i) line(c, x - 12, y, x)
      item.paint(c, x, y)
      x += item.width + 12
    }
  } }
}

function branches(rows: Box[]): Box {
  if (rows.length === 1) return rows[0]
  const width = Math.max(...rows.map(row => row.width)) + 40
  const height = rows.reduce((h, row) => h + row.height + 8, -8)
  return { width, height, paint(c, x, y) {
    let top = y - height / 2
    for (const row of rows) {
      const mid = top + row.height / 2
      line(c, x, y, x + 20, mid)
      row.paint(c, x + 20, mid)
      line(c, x + 20 + row.width, mid, x + width - 20)
      line(c, x + width - 20, mid, x + width, y)
      top += row.height + 8
    }
  } }
}

function surround(inner: Box, title: string, repeat?: { min: number; max: number }): Box {
  const width = Math.max(inner.width + (repeat ? 40 : 22), title.length * 7 + 10)
  const height = inner.height + (repeat ? 60 : 40)
  return { width, height, paint(c, x, y) {
    const left = x + (width - inner.width) / 2
    line(c, x, y, left)
    inner.paint(c, left, y)
    line(c, left + inner.width, y, x + width)
    c.fillStyle = token("foreground")
    c.fillText(title, x + 2, y - height / 2 + 6)
    if (!repeat) {
      c.save()
      c.setLineDash([4, 3])
      c.strokeStyle = token("muted-foreground")
      c.strokeRect(x, y - height / 2 + 12, width, height - 20)
      c.restore()
      return
    }
    for (const side of [-1, 1]) {
      if (side < 0 ? repeat.min > 0 : repeat.max <= 1) continue
      const mid = y + side * (inner.height / 2 + 12)
      line(c, x, y, x + 12, mid)
      line(c, x + 12, mid, x + width - 12)
      line(c, x + width - 12, mid, x + width, y)
      const tip = x + width / 2 - side * 3
      for (const dy of [-4, 4]) line(c, tip, mid, tip + side * 6, mid + dy)
    }
  } }
}

export function diagram(pattern: string) {
  let group = 0
  function layout(node: Node): Box {
    if (node.type === 5) {
      // ret emits an outer optional node for the lazy suffix in a+? etc.
      const lazy = node.value.type === 5
      const repeat = node.value.type === 5 ? node.value : node
      if (lazy) new RegExp(pattern)
      const count = repeat.min === repeat.max ? String(repeat.min) : repeat.min + "–" + (repeat.max === Infinity ? "∞" : repeat.max)
      return surround(layout(repeat.value), count + (lazy ? " times (lazy)" : " times"), repeat)
    }
    if (node.type !== 0 && node.type !== 1) return atom(label(node))
    const title = node.remember ? "group #" + ++group : node.followedBy ? "positive lookahead" :
      node.notFollowedBy ? "negative lookahead" : ""
    const body = branches((node.options ?? [node.stack ?? []]).map(stack => {
      const items: Box[] = []
      let literal = ""
      const flush = () => {
        if (literal) items.push(atom("“" + literal + "”"))
        literal = ""
      }
      for (const child of stack) {
        if (child.type === 7) literal += label(child)
        else { flush(); items.push(layout(child)) }
      }
      flush()
      return sequence(items)
    }))
    return title ? surround(body, title) : body
  }
  try {
    const body = layout(parse(pattern))
    return { width: body.width + 60, height: body.height + 20, draw(c: Context) {
      c.font = "12px monospace"
      c.textBaseline = "middle"
      c.strokeStyle = token("foreground")
      const y = body.height / 2 + 10
      line(c, 14, y, 30)
      body.paint(c, 30, y)
      line(c, body.width + 30, y, body.width + 46)
      c.fillStyle = token("foreground")
      for (const x of [14, body.width + 46]) {
        c.beginPath()
        c.arc(x, y, 5, 0, Math.PI * 2)
        c.fill()
      }
    } }
  } catch {
    return undefined
  }
}
