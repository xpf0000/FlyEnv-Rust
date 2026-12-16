import { colorScheme, Image, Scroll, Text, View } from "nsh"
import { Button, Input } from "nsh/base"
import { button, faint } from "../../../components/UI"
import { fail } from "../../../core/Notification"
import emptyLight from "../../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../../assets/icons/mkcert-empty-dark.svg"
import { Alert } from "./Alert"
import { Card, Spinner, SourceIcon, Status, type Actions } from "./Cards"
import { market } from "./controller"
import { tr } from "./lang"

function Empty(p: { label: string }) {
  return <View class="items-center py-10 gap-5">
    <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-20 h-[87px]" />
    <Text class="text-sm leading-[24.5px] text-muted-foreground">{p.label}</Text>
  </View>
}

function Heading(p: { title: string; description: string }) {
  return <View class="gap-0.5">
    <Text class="text-base font-semibold text-foreground">{tr(p.title)}</Text>
    <Text class={faint}>{tr(p.description)}</Text>
  </View>
}
export function Sources(p: { actions: Actions; input: {(): string; set(value: string): void} }) {
  const input = p.input
  const thirdParty = () => market.catalog().filter(item => !item.official)
  async function addSource() {
    const url = input().trim()
    if (!url || market.sourceBusy()) return
    await market.source(url, true)
    if (input().trim() === url) input.set("")
  }
  return (
    <Scroll testID="plugin-source-panel" class="flex-1 min-h-0">
      <View class="gap-5 pr-2">
        <Alert type="warning" text={tr("ThirdPartyWarning")} />
        <View class="rounded-lg border border-border bg-card p-4 shadow-sm">
          <Heading title="AddSourceTitle" description="AddSourceDesc" />
          <View class="mt-3 flex-row items-center gap-3">
            <Input testID="plugin-source-input" accessibilityLabel={tr("AddSourceTitle")} value={input()}
              class="min-w-0 flex-1 h-8 rounded border border-input bg-card px-3 text-sm text-foreground"
              autoCapitalize="none" autoCorrect={false} placeholder={tr("SourcePlaceholder")}
              onChange={({value}) => input.set(value)} onSubmit={() => void addSource().catch(fail)} />
            <Button testID="plugin-source-add" accessibilityLabel={tr("AddSource")} disabled={market.sourceBusy()}
              class={button + " px-3 h-8 border border-primary bg-primary hover:bg-primary-hover flex-row gap-1"}
              onPress={() => void addSource().catch(fail)}>
              <If when={market.sourceBusy()}><Spinner filled /></If>
              <Text class="text-xs text-primary-foreground">{tr("AddSource")}</Text>
            </Button>
          </View>
        </View>
        <View>
          <Heading title="SourcesTitle" description="SourcesDesc" />
          <If when={market.sources().length > 0} else={<Empty label={tr("NoSources")} />}>
            <View class="mt-3 gap-2">
              <Each of={market.sources()} key={url => url}>
                {url => <View class="flex-row items-center gap-3 rounded-lg border border-border bg-card px-4 py-3 hover:border-primary/50">
                  <View class="size-[34px] shrink-0 items-center justify-center rounded-lg bg-primary/10"><SourceIcon /></View>
                  <View class="min-w-0 flex-1 gap-0.5">
                    <Text class="text-sm font-medium text-foreground opacity-80" style={{numberOfLines:1}}>{url()}</Text>
                    <Status active text={tr("SourceConnected")} />
                  </View>
                  <Button testID={"plugin-source-remove-" + url()} disabled={market.sourceBusy()} class={button + " h-6 flex-row gap-1"}
                    onPress={() => void market.source(url(),false).catch(fail)}>
                    <If when={market.sourceBusy()}><Spinner /></If>
                    <Text class="text-xs text-destructive">{tr("Delete")}</Text>
                  </Button>
                </View>}
              </Each>
            </View>
          </If>
        </View>
        <View>
          <Heading title="ThirdParty" description="ThirdPartyDesc" />
          <If when={thirdParty().length > 0} else={<Empty label={tr("NoThirdPartyCatalog")} />}>
            <View class="mt-3 gap-3">
              <Each of={thirdParty()} key={item => item.id}>{item => <Card item={item()} actions={p.actions} />}</Each>
            </View>
          </If>
        </View>
      </View>
    </Scroll>
  )
}
