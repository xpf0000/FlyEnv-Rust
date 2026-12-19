import { Image, Scroll, signal, Text, View } from "nsh"
import { Button, Checkbox, Input, Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "nsh/base"
import icon from "../../../assets/icons/tools/chmod-calculator.svg"
import copyIcon from "../../../assets/icons/element-plus/CopyDocument.svg"
import { button, font } from "../../components/UI"
import { t } from "../../lang"
import { copyValue } from "./Client"
import { toolText as tr } from "./lang"

const groups = [
  { id: "owner", title: "Owner (u)" },
  { id: "group", title: "Group (g)" },
  { id: "public", title: "Public (o)" },
] as const

const scopes = [
  { id: "read", title: "Read (4)", bit: 4, symbol: "r" },
  { id: "write", title: "Write (2)", bit: 2, symbol: "w" },
  { id: "execute", title: "Execute (1)", bit: 1, symbol: "x" },
] as const

type Group = typeof groups[number]["id"]
type Permissions = Record<Group, number>

export function chmodRepresentations(permissions: Permissions) {
  return {
    octal: groups.map(({ id }) => permissions[id]).join(""),
    symbolic: groups.map(({ id }) =>
      scopes.map(({ bit, symbol }) => permissions[id] & bit ? symbol : "-").join("")).join(""),
  }
}

function ChmodPage() {
  const permissions = signal<Permissions>({ owner: 0, group: 0, public: 0 })
  const result = () => chmodRepresentations(permissions())
  const command = () => `chmod ${result().octal} path`
  const cell = "min-w-0 flex-1 justify-center px-3"
  const resultStyle = "h-[75px] select-text text-center font-mono text-[50px] leading-[75px] text-success"

  return <Scroll testID="chmod-calculator-scroll" class="min-h-0 flex-1">
    <View class="gap-6 px-3 pt-3">
      <Table accessibilityLabel={tr("chmodCalculatorTitle")} class="bg-card">
        <TableHeader>
          <TableRow class="h-12 items-center border-b border-border">
            <TableHead class={cell} />
            <Each of={groups} key={group => group.id}>
              {group => <TableHead class={cell}>
                <Text class="text-sm font-semibold text-muted-foreground">{group().title}</Text>
              </TableHead>}
            </Each>
          </TableRow>
        </TableHeader>
        <TableBody>
          <Each of={scopes} key={scope => scope.id}>
            {scope => <TableRow class="h-[51px] items-center border-b border-border hover:bg-accent">
              <TableCell class={cell}><Text class={font}>{scope().title}</Text></TableCell>
              <Each of={groups} key={group => group.id}>
                {group => {
                  const checked = () => !!(permissions()[group().id] & scope().bit)
                  return <TableCell class={cell}>
                    <Checkbox testID={`chmod-${group().id}-${scope().id}`}
                      accessibilityLabel={`${group().title} ${scope().title}`} checked={checked()}
                      class="self-start focus-visible:ring-2 focus-visible:ring-ring"
                      indicatorClass="size-3.5 items-center justify-center rounded-sm border border-input bg-background checked:border-primary checked:bg-primary"
                      indicator={<Text class="text-xs text-primary-foreground">{checked() ? "✓" : ""}</Text>}
                      onChange={() => {
                        const id = group().id
                        const current = permissions()
                        permissions.set({ ...current, [id]: current[id] ^ scope().bit })
                      }} />
                  </TableCell>
                }}
              </Each>
            </TableRow>}
          </Each>
        </TableBody>
      </Table>
      <Text testID="chmod-octal" class={resultStyle}>{result().octal}</Text>
      <Text testID="chmod-symbolic" class={resultStyle}>{result().symbolic}</Text>
      <View class="h-8 min-w-0 flex-row items-center overflow-hidden rounded border border-input bg-background">
        <Input testID="chmod-command" accessibilityLabel={command()} value={command()} readonly
          class="h-full min-w-0 flex-1 border-0 bg-transparent px-[11px] text-sm text-foreground" />
        <Button testID="chmod-copy" accessibilityLabel={t("copy")} class={button + " h-full w-10 shrink-0"}
          onPress={() => copyValue(command(), "success")}>
          <Image src={copyIcon} class="size-3.5 tint-foreground" />
        </Button>
      </View>
    </View>
  </Scroll>
}

export const chmodCalculatorTool = {
  id: "chmod-calculator", category: "development", icon, label: () => tr("chmodCalculatorTitle"),
  page: () => <ChmodPage />,
}
