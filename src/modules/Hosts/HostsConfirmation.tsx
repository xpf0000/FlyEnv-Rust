import { cleanup, platform, signal, Text, View, windowSize, type ViewRef } from "nsh"
import { Button, Dialog } from "nsh/base"
import { presentSheetAlerts, type WindowAlert } from "../../components/UI/confirm"

interface Question extends WindowAlert {
  id: number
  answer(accepted: boolean): void
}

// GTK's AlertDialog is attached to the root window, behind an open Sheet.
// Window quit and installation diagnostics also arrive while editing.
export function hostsConfirmation() {
  const dialogs = signal<Question[]>([])
  if (platform.os === "linux") {
    let next = 0
    const detach = presentSheetAlerts(alert => new Promise<boolean>(resolve => {
      const question: Question = {
        ...alert, id: ++next,
        answer(accepted) {
          if (dialogs().at(-1) !== question) return
          dialogs.update(stack => stack.slice(0, -1))
          resolve(accepted)
        },
      }
      dialogs.update(stack => [...stack, question])
    }))
    cleanup(() => {
      detach()
      for (const question of dialogs().slice().reverse()) question.answer(false)
    })
  }
  return dialogs
}

const action = "items-center justify-center rounded-lg border px-4 py-[7px] focus-visible:outline "
const surface = "bg-white dark:bg-[#171717] border-[#e5e5e5] dark:border-[#262626] "
const label = "text-[#0a0a0a] dark:text-[#fafafa] "
const arrows = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"]

export function HostsConfirmationDialog(p: { question: Question }) {
  const { title, description, accept, cancel, answer } = p.question
  let primary: ViewRef | undefined
  let secondary: ViewRef | undefined
  return <Dialog open role="alertdialog" testID="hosts-confirmation" animation="none"
    accessibilityLabel={title} accessibilityDescription={description}
    onOpen={() => primary?.focus()} closeOnEscape={!!cancel} closeOnBackdropPress={false}
    onOpenChange={event => { if (!event.open) answer(false) }}
    class={surface + "m-auto rounded-xl border p-5 shadow-lg"}
    style={{width: Math.min(340, windowSize().width - 32)}}>
    <Text class={label + "text-[17px] font-semibold"}>{title}</Text>
    <Text class="mt-1.5 text-sm text-[#737373] dark:text-[#a3a3a3]">{description}</Text>
    <View class="mt-5 flex-row justify-end gap-2">
      <If when={!!cancel}>
        <View captureKeys={arrows} onKeyDown={({key}) => { if (arrows.includes(key)) primary?.focus() }}>
          <Button testID="hosts-reject" ref={view => { secondary = view }}
            onPress={() => answer(false)} accessibilityLabel={cancel}
            class={action + surface + "hover:bg-[#f5f5f5] active:bg-[#e5e5e5] dark:hover:bg-[#262626] dark:active:bg-[#404040]"}>
            <Text class={label + "text-sm font-medium"}>{cancel}</Text>
          </Button>
        </View>
      </If>
      <View captureKeys={arrows} onKeyDown={({key}) => { if (arrows.includes(key)) secondary?.focus() }}>
        <Button testID="hosts-approve" ref={view => { primary = view }}
          onPress={() => answer(true)} accessibilityLabel={accept}
          class={action + "bg-[#171717] border-[#171717] hover:bg-[#262626] dark:bg-[#fafafa] dark:border-[#fafafa] dark:hover:bg-[#e5e5e5]"}>
          <Text class="text-sm font-medium text-[#fafafa] dark:text-[#171717]">{accept}</Text>
        </Button>
      </View>
    </View>
  </Dialog>
}
