import { Clipboard, Image, cleanup, Scroll, signal, Text, View } from "nsh"
import { Button, TextView, type TextViewCodeBlock } from "nsh/base"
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

function RegexCheatsheet() {
  return <Scroll testID="tools-regex-cheatsheet" class="min-h-0 flex-1">
    <View class="p-3 pb-0">
      <TextView class="w-full max-w-[650px] text-foreground" selectable
        markdown={regexEnglish.markdown} options={{ html: false, images: false }}
        classes={prose} links="open" />
    </View>
  </Scroll>
}

export const gitCheatsheetTool = {
  id: "git-cheatsheet", icon: developmentIcon, category: "development",
  label: () => tr("gitCheatsheetTitle"), page: GitCheatsheet,
}

export const regexCheatsheetTool = {
  id: "regex-cheatsheet", icon: developmentIcon, category: "development",
  label: () => tr("regexCheatsheetTitle"), page: RegexCheatsheet,
}
