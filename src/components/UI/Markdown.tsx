import { Clipboard, Image, Text, View, cleanup, computed, signal } from "nsh"
import {
  Button, Link, TextView, type MarkdownOptions, type TextViewBlock, type TextViewClasses,
  type TextViewCodeBlock, type TextViewCustomNode, type TextViewInline, type TextViewProps, type TextViewStyles,
} from "nsh/base"
import checkIcon from "../../../assets/icons/element-plus/Check.svg"
import copyIcon from "../../../assets/icons/element-plus/CopyDocument.svg"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import { normalizeMarkdownTables } from "./MarkdownTables"

type HighlightSpan = { text: string; color: string; italic?: boolean }
export type MarkdownSource = string | {
  markdown: string
  codeHighlights?: Record<string, readonly HighlightSpan[]>
}

const prose: TextViewClasses = {
  root: "gap-5 text-base text-[#334155] dark:text-[#cbd5e1]",
  heading: "text-[#0f172a] dark:text-white",
  heading1: "text-4xl font-extrabold",
  heading2: "text-2xl font-bold",
  heading3: "text-xl font-semibold",
  heading4: "text-base font-semibold",
  code: "font-semibold text-[#0f172a] dark:text-white bg-transparent",
  strong: "text-[#0f172a] dark:text-white",
  link: "font-medium text-[#0f172a] dark:text-white underline",
  table: "text-sm leading-6",
  tableGrid: "border-0",
  tableHead: "bg-transparent",
  tableCell: "border-r-0 px-0 py-2",
  tableHeaderCell: "text-sm font-semibold text-[#0f172a] dark:text-white",
}

const proseStyles: TextViewStyles = {
  root: { lineHeight: 28 },
  heading: { letterSpacing: 0 },
  heading1: { lineHeight: 40, marginBottom: 10 },
  heading2: { lineHeight: 32, marginBottom: 4 },
  heading3: { lineHeight: 32 },
  heading4: { lineHeight: 24 },
  // Slate starts each item at 32pt. TextView already supplies 21pt per row.
  list: { paddingStart: 11, gap: 8 },
  listMarker: { display: "none" },
  taskMarker: { display: "flex" },
}

export function parseMarkdown(source: string, options?: MarkdownOptions) {
  return TextView.parse(normalizeMarkdownTables(source), { html: false, images: false, ...options })
}

type MarkdownLink = Extract<TextViewInline, { type: "link" }>
type ListCodeLayout = "list" | "after-tight-paragraph"

function prepareBlocks(
  blocks: TextViewBlock[], openLinks: boolean, listCodes: Map<string, ListCodeLayout>,
  parent = "", listItem?: "tight" | "loose",
): TextViewBlock[] {
  return blocks.map((block, index) => {
    const id = parent + (index + 1)
    if (block.type === "codeBlock") {
      if (listItem) {
        const joined = listItem === "tight" && blocks[index - 1]?.type === "paragraph"
        listCodes.set(id, joined ? "after-tight-paragraph" : "list")
      }
      return { ...block, id }
    }

    if (block.type === "list") {
      const links = block.items.map(({ checked, children }) => {
        const paragraph = children[0]
        if (checked !== undefined || children.length !== 1 ||
            paragraph?.type !== "paragraph" || paragraph.content.length !== 1) return
        const inline = paragraph.content[0]
        if (inline.type === "link" && /^https?:\/\//i.test(inline.url)) return inline
      })
      if (openLinks && !block.ordered && links.length && links.every((link): link is MarkdownLink => link !== undefined)) {
        return { type: "custom", name: "external-link-list", data: links }
      }
      return { ...block, items: block.items.map((item, i) => ({
        ...item,
        children: prepareBlocks(item.children, openLinks, listCodes, id + "-" + (i + 1) + "-",
          block.loose ? "loose" : "tight"),
      })) }
    }
    if (block.type === "blockquote" || block.type === "details") {
      return { ...block, children: prepareBlocks(block.children, openLinks, listCodes, id + "-") }
    }
    return block
  })
}

function ExternalLinkList(p: { links: MarkdownLink[] }) {
  return <View class="items-start gap-2 ps-8">
    <Each of={p.links} key={(_, index) => index}>{item => {
      const label = () => TextView.plainText({ blocks: [{ type: "paragraph", content: item().content }] })
      return <Link href={item().url} accessibilityLabel={label()}
        class="rounded-sm focus-visible:ring-2 focus-visible:ring-ring">
        <Text class="text-base font-medium leading-7 text-[#0f172a] dark:text-white underline">{label()}</Text>
      </Link>
    }}</Each>
  </View>
}

const codeFont = "Menlo, Consolas, monospace"
const codeStyles: TextViewStyles = {
  root: { fontSize: 14.4, lineHeight: 24 },
  codeBlock: { borderWidth: 0, backgroundColor: "transparent", fontSize: 14.4, lineHeight: 24 },
  codeBlockCode: { padding: 0, fontFamily: codeFont, fontSize: 14.4, lineHeight: 24 },
}
const highlightedCodeStyles: TextViewStyles = {
  ...codeStyles,
  codeBlockCode: { padding: 0, fontFamily: "system-ui", fontSize: 14.4, lineHeight: 24 },
}

function CodeBlock(p: { block: TextViewCodeBlock; highlights?: readonly HighlightSpan[]; listLayout?: ListCodeLayout }) {
  const copied = signal(false)
  let timer: ReturnType<typeof setTimeout> | undefined
  let generation = 0
  cleanup(() => {
    generation++
    clearTimeout(timer)
  })
  const copy = async () => {
    const request = ++generation
    try {
      const result = await Clipboard.writeText(p.block.code)
      if (request !== generation) return
      if (result === "failed") {
        notify("clipboardError", undefined, true)
        return
      }
      notify("copied")
      copied.set(true)
      clearTimeout(timer)
      timer = setTimeout(() => copied.set(false), 2000)
    } catch (error) {
      if (request === generation) fail(error)
    }
  }
  const content = () => p.highlights?.map(({ text, color, italic }): TextViewInline => ({
    type: "textStyle", content: italic
      ? [{ type: "emphasis", content: [{ type: "text", text }] }]
      : [{ type: "text", text }], color,
  }))
  return <View testID={"markdown-code-block-" + p.block.id}
    class="rounded-lg bg-[#1e293b] dark:bg-[#0f172a] px-6 py-2"
    style={{ marginBottom: p.listLayout ? 16 : 7, marginTop: p.listLayout === "after-tight-paragraph" ? -3.75 : 0 }}>
    <View class="flex-row items-start gap-4">
      <TextView class="min-w-0 flex-1 text-[#e1e4e8]" selectable codeBlockLanguageLabel={false}
        styles={p.highlights ? highlightedCodeStyles : codeStyles}
        document={{ blocks: [{ ...p.block, type: "codeBlock", wrap: true, content: content() }] }} />
      <Button testID={"markdown-copy-code-" + p.block.id} accessibilityLabel={t("copy")}
        class="w-[30px] h-6 shrink-0 rounded items-center justify-center group focus-visible:ring-2 focus-visible:ring-ring"
        onPress={() => void copy()}>
        <Image src={copied() ? checkIcon : copyIcon}
          class={"size-3.5 " + (copied() ? "tint-success" : "tint-[#94a3b8] group-hover:tint-[#409eff]")} />
      </Button>
    </View>
  </View>
}

type MarkdownProps = Pick<TextViewProps, "class" | "testID" | "links" | "options" | "onLinkPress"> & {
  source: MarkdownSource
  bodyColorClass?: string
}

/** Shared native treatment for FlyEnv articles and Markdown previews. */
export function Markdown(p: MarkdownProps) {
  const source = () => typeof p.source === "string" ? { markdown: p.source } : p.source
  const rendered = computed(() => {
    const parsed = parseMarkdown(source().markdown, p.options)
    const openLinks = p.links === "open" && !p.onLinkPress
    const listCodes = new Map<string, ListCodeLayout>()
    return {
      listCodes,
      document: {
        ...parsed,
        blocks: prepareBlocks(parsed.blocks, openLinks, listCodes),
        footnotes: parsed.footnotes?.map(note => ({
          ...note, children: prepareBlocks(note.children, openLinks, listCodes, "footnote-" + note.index + "-"),
        })),
      },
    }
  })
  return <TextView testID={p.testID} class={"w-full max-w-[655px] " + (p.class ?? "")}
    document={rendered().document} selectable links={p.links} onLinkPress={p.onLinkPress}
    classes={p.bodyColorClass ? { ...prose, root: "gap-5 text-base " + p.bodyColorClass } : prose} styles={proseStyles}
    renderCodeBlock={block => <CodeBlock block={block} highlights={source().codeHighlights?.[block.code]}
      listLayout={rendered().listCodes.get(block.id ?? "")} />}
    renderCustom={(node: TextViewCustomNode) => node.name === "external-link-list"
      ? <ExternalLinkList links={node.data as MarkdownLink[]} /> : <Text>{node.text}</Text>} />
}
