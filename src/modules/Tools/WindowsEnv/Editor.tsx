import { Image, reduceMotion, Text, View, windowSize } from "nsh"
import { Button, Dialog, Input } from "nsh/base"
import close from "../../../../assets/icons/element-plus/Close.svg"
import folder from "../../../../assets/icons/element-plus/FolderOpened.svg"
import { MessageLayer } from "../../../components/UI/MessageLayer"
import { t } from "../../../lang"
import { toolText as tr } from "../lang"
import type { Environment } from "./Controller"

export function Editor(p: {owner: Environment}) {
  const state = p.owner
  const title = () => tr((state.editing()?.index ?? -1) < 0 ? "envAdd" : "envEdit")
  return <Dialog open testID="env-dialog" accessibilityLabel={title()}
    onOpenChange={({open})=>{if(!open) state.cancelEdit()}}
    animation={reduceMotion() ? "none" : "fade"} backdropClass="bg-black/50"
    class="mx-auto mb-auto rounded bg-dialog p-4 shadow-lg"
    style={{width:windowSize().width / 2,marginTop:windowSize().height * .15}}>
    <View class="h-[40.5px] shrink-0">
      <Text class="text-lg font-normal text-helper-heading" style={{lineHeight:25}}>{title()}</Text>
      <Button testID="env-dismiss" class="absolute -top-4 -right-4 size-12 group items-center justify-center"
        accessibilityLabel={t("close")} onPress={state.cancelEdit}>
        <Image src={close} class="size-4 -mt-1 tint-disabled group-hover:tint-primary" />
      </Button>
    </View>
    <View testID="env-edit-field" class="h-8 flex-row">
      <Input testID="env-edit-input" accessibilityLabel="PATH" autoCorrect={false}
        value={state.editing()?.path ?? ""} onChange={e=>state.change(e.value)}
        class="flex-1 min-w-0 rounded-l border border-form-border focus:border-primary bg-card px-[11px] text-sm text-dialog-foreground" />
      <Button testID="env-folder" accessibilityLabel={t("directory")} onPress={()=>void state.choose()}
        class="-ml-px w-[46px] h-8 items-center justify-center rounded-r border border-form-border bg-muted dark:bg-[#262727]">
        <Image src={folder} class="size-3.5 tint-helper-secondary" />
      </Button>
    </View>
    <View class="flex-row justify-end pt-4 gap-3">
      <Button testID="env-edit-cancel" accessibilityLabel={t("cancel")} onPress={state.cancelEdit}
        class="group h-8 items-center justify-center px-[15px] bg-dialog rounded border border-form-border hover:bg-helper-button-hover hover:border-helper-button-edge">
        <Text class="text-sm text-dialog-foreground font-medium group-hover:text-primary">{t("cancel")}</Text>
      </Button>
      <Button testID="env-edit-ok" accessibilityLabel={tr("envOK")} onPress={()=>void state.submit()}
        class="h-8 items-center justify-center px-[15px] bg-primary rounded border border-primary hover:bg-primary-hover">
        <Text class="text-sm text-primary-foreground font-medium">{tr("envOK")}</Text>
      </Button>
    </View>
    <MessageLayer modal />
  </Dialog>
}
