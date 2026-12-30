import { FlyEnv } from "flyenv-native"
import { Clipboard, Image, Text, View } from "nsh"
import { Button } from "nsh/base"
import envIcon from "../../../../assets/icons/tools/env.svg"
import plus from "../../../../assets/icons/element-plus/Plus.svg"
import refresh from "../../../../assets/icons/element-plus/Refresh.svg"
import settings from "../../../../assets/icons/element-plus/SetUp.svg"
import { onWindowsCommandChange } from "../../../components/ServiceManager/Commands"
import { Glyph } from "../../../components/UI"
import { messageError, messageSuccess } from "../../../core/Notification"
import { t } from "../../../lang"
import type { ToolClient } from "../Client"
import { toolText as tr } from "../lang"
import { createEnvironment, type Environment } from "./Controller"
import { Editor } from "./Editor"
import { Table } from "./Table"

function Toolbar(p: {owner:Environment}) {
  const state = p.owner
  const link="size-[26px] items-center justify-center group focus-visible:outline disabled:opacity-50"
  return <View class="flex-row items-center h-[26px] mb-2 shrink-0">
    <Text class="text-sm text-dialog-foreground mr-2">PATH</Text>
    <Button testID="env-add" disabled={state.busy()} accessibilityLabel={tr("envAdd")} class={link}
      onPress={()=>state.edit(-1)}>
      <Image src={plus} class="size-5 tint-dialog-foreground group-hover:tint-primary" />
    </Button>
    <Button testID="env-refresh" disabled={state.busy()} accessibilityLabel={t("refresh")} class={link+" ml-3"}
      onPress={()=>void state.refresh()}>
      <If when={state.busy()} else={<Image src={refresh} class="size-5 tint-dialog-foreground group-hover:tint-primary" />}>
        <Glyph name="Loading" spinning size={14} />
      </If>
    </Button>
    <Button testID="env-properties" accessibilityLabel={tr("toolSystemEnv")} class={link+" ml-3"}
      onPress={()=>void state.properties()}>
      <Image src={settings} class="size-5 tint-dialog-foreground group-hover:tint-primary" />
    </Button>
    <View testID="env-actions" class="flex-row items-center ml-2">
      <Button testID="env-cancel" accessibilityLabel={t("cancel")} disabled={state.busy()} onPress={state.cancel}
        class="group rounded-l border border-form-border bg-card px-[11px] h-6 items-center justify-center hover:bg-helper-button-hover hover:border-helper-button-edge disabled:opacity-50">
        <Text class="text-xs font-medium text-dialog-foreground group-hover:text-primary">{t("cancel")}</Text>
      </Button>
      <Button testID="env-save" accessibilityLabel={t("save")} disabled={!state.dirty()} onPress={()=>void state.save()}
        class="-ml-px rounded-r border border-primary bg-primary px-[11px] h-6 items-center justify-center hover:bg-primary-hover disabled:opacity-50">
        <Text class="text-xs font-medium text-primary-foreground">{t("save")}</Text>
        <If when={state.dirty()}>
          <View testID="env-unsaved" class="absolute top-px right-[3px] size-2 rounded-full bg-error-label border border-card" />
        </If>
      </Button>
    </View>
  </View>
}

function Page(p: {owner:Environment}) {
  p.owner.cancelEdit()
  void p.owner.refresh()
  return <View testID="env-windows" class="flex-1 min-h-0 min-w-0">
    <Toolbar owner={p.owner} />
    <Table owner={p.owner} />
    <If when={!!p.owner.editing()}><Editor owner={p.owner} /></If>
  </View>
}

export function environmentDefinition(owner: Environment) {
  return {
    id:"SystemEnv",icon:envIcon,category:"development",label:()=>tr("toolSystemEnv"),
    page:()=><Page owner={owner} />, running:owner.busy, dispose:owner.dispose,
  }
}

export type PathWrite = (commit: () => Promise<boolean>) => Promise<boolean>

export function createWindowsEnvironment(client: ToolClient, write: PathWrite) {
  const owner=createEnvironment({
    list:()=>client.specific("envPathList",{}),
    update:input=>write(()=>client.specific("envPathUpdate",input)),
    open:path=>client.specific("envPathOpen",{path}),
    check:path=>client.specific("envPathCheck",{path}),
    properties:()=>client.specific("openSysdmCpl",{}),
    choose:()=>FlyEnv.chooseProjectDirectory(),
    copy(value) {
      void Clipboard.writeText(value).then(result=>{
        if (result==="failed") messageError(t("clipboardError"),"")
        else messageSuccess("tools.envCopy")
      }, e=>messageError(e,""))
    },
    error:e=>messageError(e,""),
    invalid:()=>messageError(tr("envInvalidPath"),""),
    conflict:()=>messageError(tr("envConflict"),""),
  })
  const detach=onWindowsCommandChange(()=>{void owner.refresh()})
  return {...environmentDefinition(owner), dispose(){detach();owner.dispose()}}
}
