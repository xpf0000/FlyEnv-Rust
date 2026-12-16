// FlyEnv c39c72d plugins/kafka/render/Topics.vue
import { colorScheme, computed, effect, Image, List, reduceMotion, signal, Text, untracked, View, windowSize } from "nsh"
import { Button, Dialog, Input } from "nsh/base"
import { button, panel, Tip } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import { t } from "../../../lang"
import emptyLight from "../../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../../assets/icons/mkcert-empty-dark.svg"
import warning from "../../../../assets/icons/element-plus/WarningFilled.svg"
import { KafkaT } from "./lang"
import type { TopicsController } from "./TopicController"

const base = button + " flex-row h-8 rounded border px-[15px]"
const normal = base + " border-form-border bg-dialog"
const primary = base + " bg-primary border-primary hover:bg-primary-hover"
const text = "text-sm text-dialog-foreground"
const closeButton = "size-6 items-center justify-center focus-visible:outline"

function Spinner(p: { small?: boolean }) {
  return <Image src={icon("Loading")} class={(p.small ? "size-3.5 mr-1" : "size-10 tint-primary")
    + (reduceMotion() ? "" : " animate-spin")} />
}

function CreateTopic(p: { model: TopicsController }) {
  const model = p.model
  const name = signal("")
  const partitions = signal("1")
  const busy = () => model.operation() === "create"
  const close = () => { if (!busy()) model.close() }
  const submit = () => void model.create(name(), Number(partitions()))
  const label = "w-[90px] pr-3 text-right " + text
  const adjust = (delta: number) => partitions.set(String(Math.max(1, Math.min(100, Number(partitions()) + delta))))
  return <Dialog testID="kafka-topic-create" role="dialog" accessibilityLabel={KafkaT("createTopic")}
    animation={reduceMotion() ? "none" : "fade"} backdropClass="bg-black/50"
    closeOnEscape={!busy()} closeOnBackdropPress={!busy()} onOpenChange={e => { if (!e.open) close() }}
    class="mx-auto mb-auto rounded bg-dialog p-4 shadow-lg" style={{ width: 420, marginTop: windowSize().height * .15 }}>
    <View class="h-[40.5px] flex-row justify-between">
      <Text class="text-lg leading-[25px] text-dialog-foreground">{KafkaT("createTopic")}</Text>
      <Button class={closeButton + " -mt-1 -mr-1"} accessibilityLabel={t("close")} disabled={busy()} onPress={close}>
        <Image src={icon("close")} class="size-3 tint-disabled" />
      </Button>
    </View>
    <If when={!!model.error()}>
      <View class="mb-3 rounded px-3 py-2 bg-error-alert">
        <Text testID="kafka-topic-error" accessibilityLiveRegion="assertive" class="text-sm text-error-label">{model.error()}</Text>
      </View>
    </If>
    <View class="flex-row items-center mb-[18px]">
      <Text class={label}>{t("name")}</Text>
      <Input testID="kafka-topic-name" accessibilityLabel={t("name")} autoCapitalize="none" autoCorrect={false}
        class={"h-8 flex-1 rounded border border-form-border focus:border-primary px-[11px] " + text}
        placeholder="my-topic" value={name()} disabled={busy()} onChange={e => name.set(e.value)} onSubmit={submit} />
    </View>
    <View class="flex-row items-center mb-[18px]">
      <Text class={label}>{KafkaT("partitions")}</Text>
      <View class="h-8 w-[150px] flex-row overflow-hidden rounded border border-form-border">
        <Button class="w-[31px] bg-card items-center justify-center border-r border-form-border disabled:opacity-40"
          testID="kafka-topic-minus" disabled={busy() || Number(partitions()) <= 1} onPress={() => adjust(-1)}>
          <Text class={text}>−</Text>
        </Button>
        <Input testID="kafka-topic-partitions" accessibilityLabel={KafkaT("partitions")} class={"flex-1 text-center " + text}
          value={partitions()} disabled={busy()} onSubmit={submit}
          onChange={e => { if (/^[0-9]*$/.test(e.value)) partitions.set(e.value) }} />
        <Button class="w-[31px] bg-card items-center justify-center border-l border-form-border disabled:opacity-40"
          testID="kafka-topic-plus" disabled={busy() || Number(partitions()) >= 100} onPress={() => adjust(1)}>
          <Text class={text}>+</Text>
        </Button>
      </View>
    </View>
    <View class="flex-row pt-4 justify-end gap-3">
      <Button testID="kafka-topic-cancel" class={normal} disabled={busy()} onPress={close}>
        <Text class={text}>{t("cancel")}</Text>
      </Button>
      <Button testID="kafka-topic-save" class={primary} disabled={busy()} onPress={submit}>
        <If when={busy()}><Spinner small /></If>
        <Text class="text-sm text-primary-foreground">{t("kafka.confirm")}</Text>
      </Button>
    </View>
  </Dialog>
}

function DeleteTopic(p: { model: TopicsController }) {
  return <Dialog testID="kafka-delete-confirm" role="alertdialog" accessibilityLabel={t("kafka.delAlertTitle")}
    accessibilityDescription={t("kafka.delAlertContent")} animation={reduceMotion() ? "none" : "fade"}
    class="m-auto w-[420px] rounded bg-dialog p-3 shadow-lg" backdropClass="bg-black/50"
    onOpenChange={e => { if (!e.open) p.model.close() }}>
    <View class="flex-row items-center justify-between">
      <Text class="text-lg leading-6 text-dialog-foreground">{t("kafka.delAlertTitle")}</Text>
      <Button accessibilityLabel={t("cancel")} class={closeButton} onPress={p.model.close}>
        <Image src={icon("close")} class="size-3 tint-disabled" />
      </Button>
    </View>
    <View class="flex-row py-2 gap-3 items-center">
      <Image src={warning} class="size-6 shrink-0 tint-brew-warning" />
      <Text class={text}>{t("kafka.delAlertContent")}</Text>
    </View>
    <View class="flex-row justify-end gap-3 pt-2">
      <Button testID="kafka-delete-cancel" class={normal} onPress={p.model.close}>
        <Text class={text}>{t("cancel")}</Text>
      </Button>
      <Button testID="kafka-delete-ok" class={primary} onPress={() => void p.model.remove()}>
        <Text class="text-sm text-primary-foreground">{t("kafka.confirm")}</Text>
      </Button>
    </View>
  </Dialog>
}

export function Topics(p: { bin?: string; javaHome?: string; model: TopicsController }) {
  const model = p.model
  const selection = computed(() => JSON.stringify([p.bin, p.javaHome]))
  effect(() => {
    selection()
    return untracked(() => model.select(p.bin && p.javaHome ? { bin: p.bin, javaHome: p.javaHome } : undefined))
  })
  const available = () => !!p.bin && !!p.javaHome
  const busy = () => !!model.operation()
  const heading = "text-sm font-semibold text-muted-foreground"
  return <View testID="kafka-topics" class={panel}>
    <View class="flex-row h-[61px] px-3 items-center justify-between border-b border-border">
      <Text class="text-base text-foreground">{KafkaT("topics")}</Text>
      <View class="flex-row gap-5">
        <Button testID="kafka-topics-refresh" class={normal} disabled={!available() || busy()} onPress={() => void model.refresh()}>
          <If when={busy()}><Spinner small /></If>
          <Text class={text}>{t("refresh")}</Text>
        </Button>
        <Button testID="kafka-topic-add" class={primary} disabled={!available() || busy() || model.unconfirmed()} onPress={() => model.creating.set(true)}>
          <Text class="text-sm text-primary-foreground">{t("add")}</Text>
        </Button>
      </View>
    </View>
    <View class="flex-1 min-h-0 p-2">
      <If when={!available()}>
        <View testID={p.bin ? "kafka-topics-no-java" : "kafka-topics-no-version"} class="items-center py-10 gap-5">
          <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
          <Text class="text-sm leading-[24.5px] text-muted-foreground">
            {KafkaT(p.bin ? "bindJavaFirst" : "selectKafkaVersionFirst")}
          </Text>
        </View>
      </If>
      <If when={available() && model.unconfirmed() && !busy()}>
        <Text testID="kafka-topics-unconfirmed" accessibilityLiveRegion="assertive"
          class="p-2 bg-error-alert text-error-label text-sm">{KafkaT("topicUnconfirmed")}</Text>
      </If>
      <If when={available()}>
        <View class={model.names().length ? "flex-1 min-h-0" : ""}>
          <View class="h-[49.2px] flex-row items-center border-b border-border">
            <Text class={heading + " pl-3 flex-1"}>{t("name")}</Text>
            <Text class={heading + " w-[120px] text-center"}>{t("action")}</Text>
          </View>
          <If when={model.names().length > 0} else={
            <View testID="kafka-topics-empty" class="h-[60px] items-center justify-center border-b border-border">
              <Text class="text-sm text-muted-foreground">{t("kafka.noData")}</Text>
            </View>
          }>
            <List class="flex-1 min-h-0" each={model.names()} keyExtractor={name => name} estimatedItemSize={49.2}>
              {name => <View testID={"kafka-topic-" + name()} class="h-[49.2px] flex-row items-center border-b border-border hover:bg-accent">
                <Text class="text-sm flex-1 min-w-0 pl-3 text-foreground" style={{ numberOfLines: 1 }}
                  tooltip={<Tip text={name()} fileTool />}>{name()}</Text>
                <View class="w-[120px] items-center">
                  <Button testID={"kafka-topic-delete-" + name()} disabled={busy() || model.unconfirmed()} class={button + " px-1 h-5"}
                    onPress={() => model.deleting.set(name())}>
                    <Text class="text-sm text-destructive">{t("kafka.delete")}</Text>
                  </Button>
                </View>
              </View>}
            </List>
          </If>
          <If when={busy() && model.operation() !== "create"}>
            <View testID="kafka-topics-loading" class="absolute inset-0 items-center justify-center bg-white/90 dark:bg-black/80"
              accessibilityState={{ busy: true }}><Spinner /></View>
          </If>
        </View>
      </If>
    </View>
    <If when={model.creating()}><CreateTopic model={model} /></If>
    <If when={!!model.deleting()}><DeleteTopic model={model} /></If>
  </View>
}
