import { Scroll, signal, Text, View } from "nsh"
import { Input } from "nsh/base"
import webIcon from "../../../assets/icons/tools/reference-web.svg"
import { outline } from "../../components/UI"
import { toolText as tr } from "./lang"
import { codesByCategories } from "./reference/HttpStatusCodes"

const searchEntries = codesByCategories.flatMap(({ category, codes }) => codes.map(code => ({
  code,
  fields: [code.code, code.name, code.description, code.type, category].map(value => String(value).toLowerCase()),
})))

function HttpStatusCodes() {
  const search = signal("")
  const groups = () => {
    const query = search().toLowerCase()
    if (!query.trim()) return codesByCategories
    const codes = searchEntries.filter(entry =>
      entry.fields.some(field => field.includes(query) || query.includes(field)),
    ).map(entry => entry.code)
    return [{ category: "Search results", codes }]
  }
  return <Scroll testID="tools-http-status-page" class="min-h-0 flex-1">
    <View class="p-3 pb-0">
      <Input testID="http-status-search" autoFocus accessibilityLabel="Search http status"
        placeholder="Search http status..." value={search()} onChange={event => search.set(event.value)}
        class="mb-9 h-8 rounded border border-input bg-background px-3 text-sm text-foreground" />
      <Each of={groups()} key={group => group.category}>{group =>
        <View class="mb-8">
          <Text class="mb-4 text-xl text-foreground">{group().category}</Text>
          <Each of={group().codes} key={entry => entry.code}>{entry =>
            <View testID={"http-status-" + entry().code} class={outline + " mb-2 p-5"}>
              <Text class="text-lg font-bold text-foreground">{entry().code + " " + entry().name}</Text>
              <Text class="text-sm text-foreground opacity-70">
                {entry().description + (entry().type === "HTTP" ? "" : " For " + entry().type + ".")}
              </Text>
            </View>
          }</Each>
        </View>
      }</Each>
    </View>
  </Scroll>
}

export const httpStatusCodesTool = {
  id: "http-status-codes", icon: webIcon, category: "web",
  label: () => tr("httpStatusCodesTitle"), page: HttpStatusCodes,
}
