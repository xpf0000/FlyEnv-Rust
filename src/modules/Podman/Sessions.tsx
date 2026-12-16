import { Image, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Dialog } from "nsh/base"
import { BackendError, type Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { primary, secondary } from "../../components/AiGateway/Controls"
import { createManagedTask } from "../../components/Terminal/ManagedTask"
import { icon } from "../../components/UI/icons"
import { confirm } from "../../components/UI"
import { label } from "./lang"
import type { Operations, Selection } from "./Wire"

export async function withOverwrite<T>(save: (token: string) => Promise<T>) {
  let token = ""
  for (;;) {
    try { return await save(token) }
    catch (error) {
      if (!(error instanceof BackendError) || error.code !== "overwrite") throw error
      const [next, ...files] = error.message.split("\n")
      if (!/^[a-f0-9]{64}$/.test(next)) throw error
      if (!await confirm(label("host.warning"), label("overwrite") + "\n" + files.join("\n"))) return false
      token = next
    }
  }
}

type Job = {
  scope: string; id: string; name: string; action: string; resource: string; label: string
  task: ReturnType<typeof createManagedTask>
}
let serial = 0
export function sessions(client: ModuleClient<Installation, Operations>, current: () => boolean,
  refresh: (name: string, action: string, scope: string, success: boolean) => void) {
  const jobs = signal<Job[]>([])
  const visible = signal("")
  const all = () => jobs().filter(j => j.task.active())
  const pending = (scope: string) => all().filter(j => j.scope === scope)
  function start(scope: string, selection: Selection, action: string, value = "", json = "", opened?: (ok: boolean) => void) {
    const { name, id: resource } = selection
    const pair = (value: string) => ["start","stop"].includes(value) ? "switch" :
      ["upTerminal","downTerminal"].includes(value) ? "composeSwitch" : value
    const existing = pending(scope).find(j => pair(j.action) === pair(action) && j.resource === resource)
    if (existing && action !== "pull") { visible.set(existing.id); opened?.(false); return }
    const id = "podman-" + Date.now() + "-" + ++serial
    const title = value || resource || "Podman"
    const task = createManagedTask("podman", current, () => title, id, "podman-task-terminal")
    const job = { scope, id, name, action, resource, label: title, task }
    if (!current()) { opened?.(false); return }
    task.start(async size => {
      try {
      const result = await withOverwrite(overwrite => client.specific("openTask", {
        selection, key: id, action, value, json, overwrite, terminal: { ...size, confirmed: !size.resumeOnly },
      }))
      if (!result) { task.cancel(); throw new Error(label("base.cancel")) }
      opened?.(true)
      return result
      } catch (error) { opened?.(false); throw error }
    }, () => refresh(name, action, scope, task.succeeded()))
    jobs.set([job, ...all()])
    visible.set(id)
  }
  function view(): JSX.Element {
    return <Each of={all().filter(j => j.id === visible())} key={j => j.id}>{item => {
      const job = item()
      function hide() {
        if (["composeLogs", "logs", "installCompose"].includes(job.action)) {
          if (job.task.finished()) job.task.confirm()
          else job.task.cancel()
          if (job.action === "installCompose") refresh(job.name, job.action, job.scope, false)
        }
        visible.set("")
      }
      const titles: Record<string,string> = {
        rename: "podman.Rename", commit: "podman.CommitToImage", exportImage: "base.export", exportContainer: "base.export",
        logs: "base.log", composeLogs: "base.log", exec: "podman.ExecCommand", load: "base.import", import: "base.import",
        installCompose: "podman.DockerComposeInstallButton", create: "podman.Container", pull: "common.label.image",
        upTerminal: "common.action.start", downTerminal: "common.action.stop", start: "common.action.start", stop: "common.action.stop",
      }
      const title = label(titles[job.action])
      return <Dialog testID="podman-task-dialog" accessibilityLabel={title}
        onOpenChange={e => { if (!e.open) hide() }} backdropClass="bg-black/50"
        class="mx-auto mb-auto bg-onboarding-card rounded p-4 shadow-lg"
        style={{ marginTop: windowSize().height * 0.15, width: windowSize().width * 0.75, height: windowSize().height * 0.75 }}>
        <View class="h-[41.5px] shrink-0 flex-row justify-between">
          <Text class="text-lg text-dialog-foreground">{title}</Text>
          <Button testID="podman-task-close" accessibilityLabel={label("common.action.close")} class="size-7 items-center justify-center -mt-2 -mr-1" onPress={hide}>
            <Image src={icon("close")} class="size-3 tint-disabled" />
          </Button>
        </View>
        {job.task.terminal()}
        <View class="flex-row justify-end shrink-0 pt-4">
          <If when={job.task.finished()} else={
            <Button testID="podman-task-cancel" class={secondary} onPress={job.task.cancel}>
              <Text class="text-sm text-dialog-foreground">{label("base.cancel")}</Text>
            </Button>
          }>
            <Button testID="podman-task-confirm" class={primary} onPress={job.task.confirm}>
              <Text class="text-sm text-primary-foreground">{label("base.confirm")}</Text>
            </Button>
          </If>
        </View>
      </Dialog>
    }}</Each>
  }
  return {
    detached: () => <Each of={all().filter(j => j.id !== visible())} key={j => j.id}>{item =>
      <Button class="h-8 px-2 justify-center" onPress={() => visible.set(item().id)}>
        <Text class="text-xs text-primary" style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>
          {item().name + " · " + item().label}
        </Text>
      </Button>
    }</Each>,
    start, pending, view, reopen: (id: string) => visible.set(id),
    active: () => all().length > 0,
    dispose: () => { for (const job of jobs()) job.task.dispose(); jobs.set([]) },
  }
}
