import { Image, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Tip } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import { t } from "../../../lang"
import type { PackageEntry, ProjectScriptManager } from "../Wire"
import { card, header, headText, rowClass, bodyText, linkText, NoData } from "./Table"

const managers = ["npm", "yarn", "pnpm"] as const
type Copy = (value: string) => void
type Run = (entry: PackageEntry, manager: ProjectScriptManager) => void

function ScriptRow(p: { row: PackageEntry; run: Run; copy: Copy }) {
  const hover = signal(false)
  return <View class={rowClass + " hover:bg-dropdown-focus"}
    onMouseEnter={() => hover.set(true)} onMouseLeave={() => hover.set(false)}>
    <View class="w-[180px] px-3" tooltip={<Tip fileTool text={p.row.name} />}>
      <Text class={bodyText} style={{numberOfLines: 1}}>{p.row.name}</Text>
    </View>
    <Button testID={"package-copy-" + p.row.name} accessibilityLabel={t("copy") + " " + p.row.name}
      class="group min-w-0 flex-1 items-start px-3" tooltip={<Tip fileTool text={p.row.value} />}
      onPress={() => p.copy(p.row.value)}>
      <Text class={linkText} style={{numberOfLines: 1}}>{p.row.value}</Text>
    </Button>
    <Each of={managers}>{manager =>
      <View class="w-20 items-center">
        <Button testID={"script-" + manager() + "-" + encodeURIComponent(p.row.name)}
          accessibilityLabel={manager() + " " + p.row.name}
          class={"size-6 items-center justify-center focus-visible:outline " + (hover() ? "" : "opacity-0 focus-visible:opacity-100")}
          onPress={() => p.run(p.row, manager())}>
          <Image class="size-[18px] tint-success" src={icon("play")} />
        </Button>
      </View>
    }</Each>
  </View>
}

// Nodejs/projects/scripts/index.vue
export function Scripts(p: { scriptsData: PackageEntry[]; run: Run; copy: Copy }) {
  return <View class={card}>
    <View class={header}><Text class="text-base text-foreground">scripts</Text></View>
    <View class="p-5">
      <View class={rowClass}>
        <Text class={headText + " w-[180px]"}>Script Name</Text>
        <Text class={headText + " flex-1"} style={{numberOfLines: 1}}>Command</Text>
        <Each of={managers}>{name => <Text class={headText + " w-20 text-center"}>{name()}</Text>}</Each>
      </View>
      <If when={p.scriptsData.length} else={<NoData />}>
        <Each of={p.scriptsData} key={entry => entry.name}>{entry =>
          <ScriptRow row={entry()} run={p.run} copy={p.copy} />
        }</Each>
      </If>
    </View>
  </View>
}
