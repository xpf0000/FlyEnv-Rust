// FlyEnv c39c72d plugins/command-shortcuts/render/Index.vue
import { colorScheme, Image, reduceMotion, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Dialog } from "nsh/base"
import { button } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import emptyLight from "../../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../../assets/icons/mkcert-empty-dark.svg"
import Warning from "../../../../assets/icons/element-plus/WarningFilled.svg"
import type { CommandFolder, PresetCommand } from "../shared"
import { FolderCard } from "./FolderCard"
import { FolderDialog } from "./FolderDialog"
import { CommandDialog } from "./CommandDialog"
import { CommandShortcutsManager as manager } from "./manager"
import { ShortcutsT as T } from "./lang"
import { reorderGroup } from "./Reorder"

const primary = button + " h-8 px-[15px] border border-primary bg-primary hover:bg-primary-hover"
type Target = { folder: CommandFolder; preset?: PresetCommand }

function ConfirmRemoval(p: { target: Target; close: () => void }) {
  const message = () => p.target.preset
    ? T("deleteCommandConfirm", { name: p.target.preset.description })
    : T("deleteFolderConfirm", { name: p.target.folder.name })
  function remove() {
    const { folder, preset } = p.target
    p.close()
    if (preset) void manager.removeCommand(folder.id, preset.id)
    else void manager.removeFolder(folder.id)
  }
  return <Dialog testID="shortcuts-confirm" role="alertdialog" class="m-auto w-[420px] rounded bg-dialog p-3 shadow-lg"
    animation={reduceMotion() ? "none" : "fade"} backdropClass="bg-black/50"
    accessibilityLabel={T("confirmTitle")} accessibilityDescription={message()}
    onOpenChange={e => { if (!e.open) p.close() }}>
    <View class="flex-row items-center justify-between">
      <Text class="text-lg leading-6 text-dialog-foreground">{T("confirmTitle")}</Text>
      <Button accessibilityLabel={T("cancel")} class={button + " size-6"} onPress={p.close}>
        <Image src={icon("close")} class="size-3 tint-disabled" />
      </Button>
    </View>
    <View class="flex-row py-2 gap-3 items-center">
      <Image src={Warning} class="size-6 shrink-0 tint-brew-warning" />
      <Text class="flex-1 pr-3 text-sm leading-6 text-dialog-foreground">{message()}</Text>
    </View>
    <View class="flex-row justify-end gap-3 pt-2">
      <Button testID="shortcuts-cancel" class={button + " h-8 px-[15px] border border-form-border bg-dialog"} onPress={p.close}>
        <Text class="text-sm font-medium text-dialog-foreground">{T("cancel")}</Text>
      </Button>
      <Button testID="shortcuts-delete" class={primary} onPress={remove}>
        <Text class="text-sm text-primary-foreground">{T("delete")}</Text>
      </Button>
    </View>
  </Dialog>
}

export function ShortcutsPage() {
  const folderDialog = signal<{ folder?: CommandFolder }>()
  const commandDialog = signal<Target>()
  const confirmation = signal<Target>()
  const dragging = signal(false)
  const mutationBusy = () => manager.saving || dragging()
  const width = signal(0)
  const columns = () => windowSize().width >= 1536 ? 3 : windowSize().width >= 1280 ? 2 : 1
  const folders = reorderGroup({
    items: () => manager.folders,
    disabled: mutationBusy,
    dragging: active => dragging.set(active),
    save: ids => manager.reorderFolders(ids),
    grid: () => ({ columns: columns(), width: width() }),
  })
  const editFolder = (folder?: CommandFolder) => folderDialog.set({ folder })
  const editCommand = (folder: CommandFolder, preset?: PresetCommand) => commandDialog.set({ folder, preset })
  const remove = (folder: CommandFolder, preset?: PresetCommand) => confirmation.set({ folder, preset })
  void manager.load()
  return <View testID="shortcuts-page" class="flex-1 min-w-0 min-h-0 -mr-2 -mb-5">
    <View class="flex-row shrink-0 items-center justify-between gap-4 pb-3">
      <View class="min-w-0 flex-1">
        <Text class="text-xl leading-7 font-semibold text-foreground">{T("title")}</Text>
        <Text class="text-sm leading-5 text-[#71717a]">{T("subtitle")}</Text>
      </View>
      <Button testID="shortcuts-add-folder" class={primary}
        disabled={!manager.initialized || mutationBusy()} onPress={() => editFolder()}>
        <Text class="text-sm text-primary-foreground">{T("addFolder")}</Text>
      </Button>
    </View>
    <If when={!!manager.loadError}>
      <View testID="shortcuts-load-error" class="rounded mb-4 px-4 py-2 bg-error-alert">
        <Text class="text-sm leading-6 font-bold text-error-label">{T("loadFailed")}</Text>
        <Text class="text-sm leading-6 mt-1 text-error-label">{T(manager.loadError)}</Text>
        <Button testID="shortcuts-retry" class={button + " h-[25px] self-start"} disabled={manager.loading}
          onPress={() => void manager.load()}>
          <Text class="text-sm text-primary">{T("retry")}</Text>
        </Button>
      </View>
    </If>
    <Scroll testID="shortcuts-folders" class="flex-1 min-h-0" ref={folders.ref}
      onScroll={e => folders.scrolled(e.offset.y)}>
      <View class="py-5 pr-2">
        <If when={manager.loading}>
          <Image src={icon("Loading")} class={"size-6 self-center tint-primary" + (reduceMotion() ? "" : " animate-spin")} />
        </If>
        <If when={manager.initialized && !manager.folders.length} else={
          <View class="flex-row flex-wrap gap-4" onLayout={e => width.set(e.bounds.size.width)}>
            <Each of={folders.items()} key={item => item.id}>{folder =>
              <FolderCard folder={folder()} group={folders} width={Math.max(0, (width() + 16) / columns() - 16)}
                disabled={mutationBusy()} dragging={active => dragging.set(active)}
                editFolder={editFolder} editCommand={editCommand} remove={remove} />
            }</Each>
          </View>
        }>
          <View testID="shortcuts-empty" class="items-center py-10 gap-5">
            <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
            <Text class="text-sm leading-[24.5px] text-muted-foreground">{T("empty")}</Text>
            <Button testID="shortcuts-empty-add" class={primary} disabled={mutationBusy()} onPress={() => editFolder()}>
              <Text class="text-sm text-primary-foreground">{T("addFolder")}</Text>
            </Button>
          </View>
        </If>
      </View>
    </Scroll>
    <If when={!!folderDialog()}>
      <FolderDialog folder={folderDialog()?.folder} onClose={() => folderDialog.set(undefined)} />
    </If>
    <If when={!!commandDialog()}>
      <CommandDialog folder={commandDialog()!.folder} preset={commandDialog()?.preset} onClose={() => commandDialog.set(undefined)} />
    </If>
    <If when={!!confirmation()}>
      <ConfirmRemoval target={confirmation()!} close={() => confirmation.set(undefined)} />
    </If>
  </View>
}
