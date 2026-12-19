import { Clipboard, Image, cleanup, Scroll, signal, Text, View } from "nsh"
import { Button, Link, TextView, type TextViewClasses, type TextViewCodeBlock, type TextViewInline } from "nsh/base"
import checkIcon from "../../../assets/icons/element-plus/Check.svg"
import copyIcon from "../../../assets/icons/element-plus/DocumentCopy.svg"
import developmentIcon from "../../../assets/icons/tools/reference-development.svg"
import { fail, notify } from "../../core/Notification"
import { locale, t } from "../../lang"
import { toolText as tr } from "./lang"
import gitEnglish from "./reference/git-en.json"
import gitVietnamese from "./reference/git-vi.json"
import regexEnglish from "./reference/regex-en.json"

const prose = {
  root: "text-base text-foreground",
  heading2: "text-2xl font-bold",
  heading3: "text-xl font-semibold",
  heading4: "text-base font-semibold",
}

const regexProse: TextViewClasses = {
  root: "gap-3 text-base text-foreground",
  heading2: "text-2xl font-bold leading-8",
  heading3: "text-xl font-semibold leading-8",
  heading4: "text-base font-semibold leading-6",
  code: "font-semibold",
  table: "text-sm leading-6",
  tableGrid: "border-0",
  tableHead: "bg-transparent",
  tableCell: "border-r-0 px-0 py-2",
  tableHeaderCell: "text-sm font-semibold text-foreground",
}

function GitCommand(p: { line: string }) {
  const command = () => p.line.trim()
  const copied = signal(false)
  let timer: ReturnType<typeof setTimeout> | undefined
  let active = true
  cleanup(() => {
    active = false
    clearTimeout(timer)
  })
  const copy = async () => {
    try {
      const result = await Clipboard.writeText(command())
      if (!active) return
      if (result === "failed") {
        notify("clipboardError", undefined, true)
        return
      }
      notify("copied")
      copied.set(true)
      clearTimeout(timer)
      timer = setTimeout(() => copied.set(false), 2000)
    } catch (error) {
      if (active) fail(error)
    }
  }
  return <If when={!!command() && !command().startsWith("#")}
    else={<View selectable><Text class="min-h-[19px] px-2 font-mono text-[14px] italic leading-5 text-[#64748b]">{p.line}</Text></View>}>
    <View class="min-h-6 flex-row items-center justify-between gap-4 rounded px-2 hover:bg-white/5">
      <TextView selectable codeBlockLanguageLabel={false}
        document={{ blocks: [{ type: "codeBlock", code: p.line, language: "bash", wrap: true }] }}
        class="min-w-0 flex-1" classes={{
          root: "gap-0 bg-transparent",
          codeBlock: "p-0 bg-transparent border-0 rounded-none",
          codeBlockCode: "text-[14px] leading-5 text-[#e2e8f0]",
        }} />
      <Button testID={"git-cheatsheet-copy-" + command().replace(/[^a-z0-9]+/gi, "-").replace(/-$/, "")}
        accessibilityLabel={t("copy") + " " + command()}
        class="size-6 shrink-0 items-center justify-center rounded opacity-80 hover:opacity-100 focus-visible:ring-2 focus-visible:ring-ring"
        onPress={() => void copy()}>
        <Image src={copied() ? checkIcon : copyIcon}
          class={copied() ? "size-4 tint-success" : "size-4 tint-[#94a3b8]"} />
      </Button>
    </View>
  </If>
}

function GitCodeBlock(p: { block: TextViewCodeBlock }) {
  return <View class="mb-6 rounded-lg bg-[#1e293b] px-4 py-2 dark:bg-[#0f172a]">
    <Each of={p.block.code.trim().split("\n")} key={(_, index) => index}>
      {line => <GitCommand line={line()} />}
    </Each>
  </View>
}

export function gitCheatsheetMarkdown(locale: string) {
  return (locale === "vi" ? gitVietnamese : gitEnglish).markdown
}

function GitCheatsheet() {
  return <Scroll testID="tools-git-cheatsheet" class="min-h-0 flex-1">
    <TextView class="w-full max-w-[650px] text-foreground" selectable
      markdown={gitCheatsheetMarkdown(locale())} options={{ html: false, images: false }}
      classes={prose} renderCodeBlock={block => <GitCodeBlock block={block} />} />
  </Scroll>
}

export function regexCheatsheetDocument() {
  // NSH 0.8.1 needs outer pipes to recognize the source's table body rows.
  const markdown = regexEnglish.markdown.replace(/^Expression \| Description\n:--\|:--(?:\n[^\n]+)+/gm,
    table => table.split("\n").map(line => `| ${line} |`).join("\n"))
  return TextView.parse(markdown, { html: false, images: false })
}

function RegexCheatsheet() {
  const document = regexCheatsheetDocument()
  // The memo ends with a list of external references. Give each its own native
  // focus stop and link role, which selectable inline spans don't expose.
  const references = document.blocks.at(-1)
  const links = references?.type === "list" ? references.items.flatMap(item =>
    item.children.flatMap(block => block.type === "paragraph"
      ? block.content.filter((inline): inline is Extract<TextViewInline, { type: "link" }> =>
        inline.type === "link" && !!inline.url)
      : [])) : []
  return <View class="min-h-0 flex-1 p-3 pb-0">
    <Scroll testID="tools-regex-cheatsheet" class="min-h-0 flex-1">
      <View class="w-full max-w-[655px] gap-4 pb-4">
        <TextView testID="regex-cheatsheet-document" selectable
          document={{ blocks: document.blocks.slice(0, -1) }} classes={regexProse} />
        <View class="gap-1 pl-3">
          {links.map(link => {
            const label = TextView.plainText({ blocks: [{ type: "paragraph", content: link.content }] })
            return <View class="flex-row items-center gap-4">
              <Text class="text-sm text-muted-foreground">•</Text>
              <Link href={link.url} accessibilityLabel={label}
                class="rounded-sm focus-visible:ring-2 focus-visible:ring-ring">
                <Text class="text-base font-medium leading-6 text-foreground underline">{label}</Text>
              </Link>
            </View>
          })}
        </View>
      </View>
    </Scroll>
  </View>
}

export const gitCheatsheetTool = {
  id: "git-cheatsheet", icon: developmentIcon, category: "development",
  label: () => tr("gitCheatsheetTitle"), page: GitCheatsheet,
}

export const regexCheatsheetTool = {
  id: "regex-cheatsheet", icon: developmentIcon, category: "development",
  label: () => tr("regexCheatsheetTitle"), page: RegexCheatsheet,
}
