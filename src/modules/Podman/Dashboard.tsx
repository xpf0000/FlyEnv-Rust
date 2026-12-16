import { Scroll, Text, View } from "nsh"
import { label } from "./lang"
import type { Machine } from "./Wire"

const yesNo = (value: boolean) => label(value ? "common.value.yes" : "common.value.no")
const cell = "flex-1 min-w-0 justify-center min-h-10 px-3 py-2 border-b border-r border-border"
const title = "text-sm leading-[23px] font-bold text-foreground"
const body = "text-sm leading-[23px] text-foreground select-text"

function Pair(p: { left: string; right: string; a: string | number; b: string | number }) {
  return <>
    <View class="flex-row bg-muted">
      <View class={cell}><Text class={title}>{label(p.left)}</Text></View>
      <View class={cell}><Text class={title}>{label(p.right)}</Text></View>
    </View>
    <View class="flex-row">
      <View class={cell}><Text class={body}>{String(p.a)}</Text></View>
      <View class={cell}><Text class={body}>{String(p.b)}</Text></View>
    </View>
  </>
}

export function Dashboard(p: { row: Machine }) {
  return <Scroll testID="podman-dashboard" class="flex-1 min-h-0 min-w-0 overflow-hidden">
    <View class="w-full overflow-hidden border-l border-t border-border">
      <Pair left="podman.Machine" right="common.label.state" a={p.row.name} b={p.row.state} />
      <Pair left="podman.CPU" right="podman.Memory" a={p.row.cpus} b={p.row.memory + " MB"} />
      <Pair left="podman.DiskSize" right="podman.rootful" a={p.row.disk + " GiB"} b={yesNo(p.row.rootful)} />
      <Pair left="podman.userModeNetworking" right="podman.rosetta" a={yesNo(p.row.userModeNetworking)} b={yesNo(p.row.rosetta)} />
      <Pair left="common.label.createdTime" right="podman.LastUp" a={p.row.created} b={p.row.lastUp} />
      <Pair left="podman.identityPath" right="podman.remoteUsername" a={p.row.identityPath} b={p.row.remoteUsername} />
      <Pair left="podman.SSHPort" right="podman.PodmanSocket" a={p.row.sshPort} b={p.row.socket} />
    </View>
  </Scroll>
}
