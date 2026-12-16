// FlyEnv c39c72d plugins/kafka/render/Index.vue, Service #column.
import { computed, OffscreenCanvas, Text, View, windowSize } from "nsh"
import { Button, Select } from "nsh/base"
import { t } from "../../../lang"
import { KafkaT } from "./lang"
import { kafkaJavaCandidateMajor } from "./policy"
import type { KafkaStore } from "./store"

export function JavaColumn(p: { bin: string; store: KafkaStore; openJava: () => void }) {
  const id = () => encodeURIComponent(p.bin)
  const choices = computed(() => p.store.candidates().map(candidate => ({
    value: candidate.path, title: "Java " + kafkaJavaCandidateMajor(candidate) + " · " + candidate.path,
  })))
  const measurement = new OffscreenCanvas(1, 1).getContext("2d")
  measurement.font = "14px system-ui"
  const width = computed(() => Math.min(windowSize().width - 32, choices().reduce((max, item) =>
    Math.max(max, Math.ceil(measurement.measureText(item.title).width) + 42), 140)))
  const selected = () => p.store.getBinding(p.bin)?.javaHome ?? null
  return <View class="flex-row items-center justify-center gap-2 w-full">
    <If when={p.store.initialized()} else={
      <Text class="text-xs text-muted-foreground">{t(p.store.unavailable() ? "unavailable" : "loading")}</Text>
    }>
      <If when={!!choices().length} else={
        <Button testID={"kafka-install-java-" + id()} class="h-6 justify-center" onPress={p.openJava}>
          <Text class="text-sm text-warning">{KafkaT("installCompatibleJava")}</Text>
        </Button>
      }>
        <Select testID={"kafka-java-" + id()} accessibilityLabel={KafkaT("selectJava")}
          items={choices()} value={selected()} placeholder={KafkaT("selectJava")} disabled={p.store.disabled(p.bin)}
          cover={false} offset={12} popupClass="rounded border border-border bg-popover py-[6px] shadow-md"
          popupStyle={{ width: width() }}
          itemClass="h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
          renderItem={item => <Text testID={"kafka-java-choice-" + encodeURIComponent(item.value)}
            style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{item.title}</Text>}
          onChange={({ value }) => { if (value) void p.store.setBinding(p.bin, value) }}
          trigger={<View class="h-6 w-[140px] flex-row items-center gap-2 rounded border border-form-border bg-dialog px-2 hover:border-primary disabled:bg-muted">
            <Text class={"flex-1 text-xs " + (selected() && !p.store.disabled(p.bin) ? "text-foreground" : "text-muted-foreground")}
              style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>
              {choices().find(choice => choice.value === selected())?.title ?? selected() ?? KafkaT("selectJava")}
            </Text>
            <Text class="text-xs text-muted-foreground">⌄</Text>
          </View>} />
      </If>
    </If>
  </View>
}
