import { Image, reduceMotion, Scroll, Text, View, windowSize } from "nsh"
import { Button, Dialog } from "nsh/base"
import { MemoryMaintenance as care } from "./maintenance-manager"
import { MemoryT as T } from "../lang"
import { Action, regular, small } from "./Controls"
import Close from "./icons/Close.svg"

function Project(p: { name?: string; path?: string }) {
  return <View class="flex-1 min-w-0">
    <Text class={regular + "font-medium text-memory-text"}>{p.name}</Text>
    <Text class={small}>{p.path}</Text>
  </View>
}

function Choice(p: { choice: "merge" | "reselect"; label: string; help: string }) {
  return <Button testID={"memory-conflict-" + p.choice} accessibilityLabel={T(p.label)}
    class="rounded-lg border border-memory-stroke/20 hover:border-memory-stroke bg-memory-soft/2 p-3.5 items-start focus-visible:outline"
    onPress={() => care.resolveProjectConflict(p.choice)}>
    <Text class={regular + "font-medium text-memory-text"}>{T(p.label)}</Text>
    <Text class={small + " mt-1"}>{T(p.help)}</Text>
  </Button>
}

export function ProjectConflict() {
  const cancel = () => care.resolveProjectConflict("cancel")
  return <Dialog testID="memory-conflict" role="dialog" accessibilityLabel={T("projectMergeTitle")}
    animation={reduceMotion() ? "none" : "fade"} closeOnBackdropPress={false}
    onOpenChange={e => { if (!e.open) cancel() }} backdropClass="bg-black/50"
    class="mx-auto mb-auto rounded-xl bg-memory-panel p-4 shadow-lg border border-memory-stroke/25"
    style={{ width: Math.min(580, windowSize().width * .94), marginTop: windowSize().height * .15 }}>
    <View class="flex-row items-center mb-4">
      <Text class="flex-1 text-lg text-memory-text">{T("projectMergeTitle")}</Text>
      <Button testID="memory-conflict-close" accessibilityLabel={T("cancel")} onPress={cancel}
        class="size-6 items-center justify-center focus-visible:outline">
        <Image class="size-4 tint-memory-faint" src={Close} />
      </Button>
    </View>
    <Scroll style={{ maxHeight: windowSize().height * .55 }}>
      <Text class={regular + "text-memory-text mb-3.5"}>{T("projectMergeQuestion")}</Text>
      <View class="flex-row items-center gap-3 p-3.5 mb-4 border border-memory-stroke/15 rounded-lg">
        <Project name={care.relinkOperation?.project.name} path={care.relinkOperation?.project.project_path} />
        <Text class="text-memory-text">↔</Text>
        <Project name={care.relinkOperation?.conflict?.name} path={care.relinkOperation?.conflict?.project_path} />
      </View>
      <View class="gap-2.5">
        <Choice choice="merge" label="projectMergeSame" help="projectMergeKeepBoth" />
        <Choice choice="reselect" label="projectMergeDifferent" help="projectMergeKeepSeparate" />
      </View>
    </Scroll>
    <View class="mt-4 items-end">
      <Action id="conflict-cancel" label={T("cancel")} press={cancel} />
    </View>
  </Dialog>
}
