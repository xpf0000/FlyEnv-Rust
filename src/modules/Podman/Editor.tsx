import { Image, signal, Text, windowSize } from "nsh"
import back from "../../../assets/icons/delete.svg"
import { Button, Dialog } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { confirm } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations, Project } from "./Wire"

export function editor(client: ModuleClient<Installation, Operations>) {
  const target = signal("")
  const path = signal("")
  const discard = () => confirm(t("reload"), t("discard"))
  const document = new DocumentController({
    read: () => client.readConfig(target()), save: client.saveConfig,
    discard, saved: () => notify("success"), fail,
  })
  async function close() {
    if (document.saving() || document.loading() || (document.dirty() && !await discard())) return
    target.set("")
    document.file.set(null)
    document.replaceDraft("")
  }
  return {
    dirty: document.dirty, active: () => !!target(),
    edit: (row: Project, i: number) => { path.set(row.paths[i]); target.set(row.id + ":" + i) },
    view: () => <If when={!!target()}>
      <Dialog testID="podman-editor" accessibilityLabel="Compose YAML" class="ml-auto h-full bg-card"
        style={{ width: windowSize().width * 0.75 }} backdropClass="bg-black/50"
        onOpenChange={e => { if (!e.open) void close() }}>
        <Button testID="podman-editor-back" class="h-12 shrink-0 flex-row items-center pl-3 pr-5 gap-3" onPress={() => void close()}>
          <Image src={back} class="size-4 tint-foreground" />
          <Text class="flex-1 text-sm text-foreground" style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{path()}</Text>
        </Button>
        <Configuration fileOnly editorId="podman-config-editor" document={document} drawer language="yaml"
          tools={client.configToolsFor(target())} />
      </Dialog>
    </If>,
  }
}
