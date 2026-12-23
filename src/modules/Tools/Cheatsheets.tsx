import { Scroll, View } from "nsh"
import developmentIcon from "../../../assets/icons/tools/reference-development.svg"
import { Markdown, parseMarkdown } from "../../components/UI/Markdown"
import { locale } from "../../lang"
import { toolText as tr } from "./lang"
import gitEnglish from "./reference/git-en.json"
import gitVietnamese from "./reference/git-vi.json"
import gitHighlights from "./reference/git-highlights.json"
import regexEnglish from "./reference/regex-en.json"

function gitMemo(language: string) {
  return language === "vi" ? gitVietnamese : gitEnglish
}

export function gitCheatsheetMarkdown(language: string) {
  return gitMemo(language).markdown
}

function GitCheatsheet() {
  return <Scroll testID="tools-git-cheatsheet" class="min-h-0 flex-1">
    <Markdown testID="git-cheatsheet-document"
      source={{ markdown: gitCheatsheetMarkdown(locale()), codeHighlights: gitHighlights }} />
  </Scroll>
}

export function regexCheatsheetDocument() {
  return parseMarkdown(regexEnglish.markdown)
}

function RegexCheatsheet() {
  return <View class="min-h-0 flex-1 p-3 pb-0">
    <Scroll testID="tools-regex-cheatsheet" class="min-h-0 flex-1">
      <Markdown testID="regex-cheatsheet-document" source={regexEnglish.markdown} links="open" />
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
