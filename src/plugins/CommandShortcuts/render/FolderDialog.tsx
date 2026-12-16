// FlyEnv c39c72d plugins/command-shortcuts/render/FolderDialog.vue
import { cleanup, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { notify } from "../../../core/Notification"
import { errorText, type CommandFolder } from "../shared"
import { ShortcutsT as T } from "./lang"
import { CommandShortcutsManager as manager } from "./manager"
import { DialogForm, FormField, requiredField, Spinner } from "./DialogForm"

export function FolderDialog(p: { folder?: CommandFolder; onClose(): void }) {
  const name = requiredField(p.folder?.name)
  const path = requiredField(p.folder?.path)
  const choosing = signal(false)
  let mounted = true
  cleanup(() => { mounted = false })

  async function choose() {
    if (choosing()) return
    choosing.set(true)
    try {
      const selected = await FlyEnv.chooseConfigDirectory(path.value())
      if (mounted && selected) path.value.set(selected)
    } catch (error) {
      if (mounted) notify(undefined, errorText(error), true)
    } finally {
      if (mounted) choosing.set(false)
    }
  }
  async function save() {
    if (manager.saving || choosing()) return
    const validName = name.validate()
    const validPath = path.validate()
    if (!validName || !validPath) return
    const saved = await manager.saveFolder({name: name.value(), path: path.value()}, p.folder?.id)
    if (saved && mounted) p.onClose()
  }
  const submit = () => void save()
  return <DialogForm kind="folder" title={T(p.folder ? "editFolder" : "addFolder")}
    choosing={choosing()} onClose={p.onClose} submit={submit}>
    <View>
      <FormField name="name" field={name} submit={submit} />
      <FormField name="path" field={path} submit={submit} append={
        <Button testID="shortcuts-choose-folder" disabled={choosing()} onPress={() => void choose()}
          class="h-8 flex-row items-center justify-center px-[15px] border-y border-r rounded-r border-form-border bg-form-nav focus-visible:outline">
          <If when={choosing()}><Spinner /></If>
          <Text class="text-sm font-medium text-disabled">{T("chooseFolder")}</Text>
        </Button>
      } />
    </View>
  </DialogForm>
}
