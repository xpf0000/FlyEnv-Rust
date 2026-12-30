import { computed, Image, OffscreenCanvas, Scroll, signal, Text, View } from "nsh"
import { Button, Popover, Tooltip } from "nsh/base"
import down from "../../../../assets/icons/element-plus/SortDown.svg"
import up from "../../../../assets/icons/element-plus/SortUp.svg"
import edit from "../../../../assets/icons/element-plus/Edit.svg"
import remove from "../../../../assets/icons/element-plus/Delete.svg"
import question from "../../../../assets/icons/element-plus/QuestionFilled.svg"
import { Glyph } from "../../../components/UI"
import { t } from "../../../lang"
import { toolText as tr } from "../lang"
import { protectedEntry, type Environment } from "./Controller"

function Delete(p: {index:number; accept():void; hidden:boolean}) {
  const active = signal(false)
  return <Popover placement="left" align="center" offset={12} open={active()} onOpenChange={e=>active.set(e.open)}
    trigger={<Button testID={"env-delete-" + p.index} accessibilityLabel={t("remove")} disabled={p.hidden}
      class="size-5 items-center justify-center disabled:opacity-0 hover:opacity-70 focus-visible:outline">
      <Image class="size-3.5 tint-error-label" src={remove} />
    </Button>}
    popupClass="w-[150px] rounded border border-helper-popover-border bg-helper-popover p-3 shadow-lg">
    <View class="absolute -right-[5px] top-1/2 -mt-[5px] size-2.5 rotate-45 bg-helper-popover border-r border-t border-helper-popover-border" />
    <View testID="env-popconfirm">
      <View class="flex-row items-center gap-1.5">
        <Image src={question} class="size-3.5 shrink-0 tint-helper-warning" />
        <Text class="min-w-0 flex-1 text-base text-dialog-foreground" style={{lineHeight:22.4}}>{tr("envDelete")}</Text>
      </View>
      <View class="flex-row items-center justify-end pt-[9px] gap-3">
        <Button testID="env-keep" accessibilityLabel={tr("envNo")} onPress={()=>active.set(false)}
          class="h-6 items-center justify-center px-[11px] hover:bg-muted rounded">
          <Text class="text-xs text-dialog-foreground font-medium">{tr("envNo")}</Text>
        </Button>
        <Button testID="env-remove" accessibilityLabel={tr("envYes")} onPress={()=>{active.set(false);p.accept()}}
          class="h-6 items-center justify-center px-3 bg-primary hover:bg-primary-hover rounded">
          <Text class="text-xs text-primary-foreground font-medium">{tr("envYes")}</Text>
        </Button>
      </View>
    </View>
  </Popover>
}

function Path(p: {measure:(s:string)=>number; owner:Environment; index:number; value:string; actual?:boolean; error?:boolean}) {
  const width=signal(0)
  // Single-line selectable text may report its full, untruncated content.
  const clipped=computed(()=>width()>0 && p.measure(p.value)>width()-30)
  return <View class="min-w-0 flex-1 h-full" onLayout={({bounds})=>width.set(bounds.size.width)}
    tooltip={p.error ? <Tooltip testID="env-invalid-tip" placement="top" delay={600} offset={12}
      class="rounded bg-foreground px-[11px] py-[6px]">
      <Text class="text-xs text-background">{tr("envErrorTip")}</Text>
    </Tooltip> : clipped() ? <Tooltip testID="env-overflow-tip" placement="top" delay={300}
      class="max-w-[480px] rounded bg-foreground px-[11px] py-[6px]">
      <Text class="text-xs text-background">{p.value}</Text>
    </Tooltip> : undefined}>
    <Button testID={(p.actual ? "env-raw-" : "env-value-") + p.index}
      accessibilityLabel={p.value || "PATH"} onPress={()=>void p.owner.visit(p.value,!!p.actual)}
      class="group flex-1 justify-center px-[15px] focus-visible:outline">
      <Text class={"text-sm font-medium " + (p.error ? "text-error-label" : "text-dialog-foreground group-hover:text-primary select-text")}
        style={{numberOfLines:1,textOverflow:"ellipsis"}}>{p.value}</Text>
    </Button>
  </View>
}

const row = "h-[49.2px] shrink-0 flex-row items-center border-b border-helper-choice-line"
const label = "text-sm font-semibold text-helper-secondary"
export function Table(p:{owner: Environment}) {
  const model = p.owner
  const canvas = new OffscreenCanvas(1,1).getContext("2d")
  canvas.font="500 14px system-ui"
  const measure=(value:string)=>canvas.measureText(value).width
  return <View testID="env-table" class="flex-1 min-h-0 bg-card overflow-hidden">
    <View class={row}>
      <Text testID="env-value-header" class={"min-w-0 flex-1 px-3 "+label}>{tr("envValue")}</Text>
      <Text class={"min-w-0 flex-1 px-3 "+label}>{tr("envRawPath")}</Text>
      <Text class={"w-[150px] text-center shrink-0 "+label}>{tr("envOperation")}</Text>
    </View>
    <If when={model.entries().length > 0} else={<View class="flex-1 items-center justify-center">
      <Text class="text-sm text-helper-secondary">{t("empty")}</Text>
    </View>}>
      <Scroll testID="env-paths" class="flex-1 min-h-0">
        <Each of={model.entries()} key={(item,i)=>i+"-"+item.path}>
          {(entry,i)=><View testID={"env-row-"+i()} class={row+" hover:bg-muted"}>
            <Path measure={measure} owner={model} index={i()} value={entry().path} />
            <Path measure={measure} owner={model} index={i()} value={entry().raw} error={entry().error} actual />
            <View class="w-[150px] shrink-0 flex-row items-center justify-center gap-3 pr-0.5 pt-0.5">
              <Button testID={"env-down-"+i()} accessibilityLabel={tr("envDown")} disabled={i()===model.entries().length-1}
                onPress={()=>model.move(i(),1)} class="size-5 items-center justify-center hover:opacity-70 disabled:opacity-0 focus-visible:outline">
                <Image src={down} class="size-3.5 tint-primary" />
              </Button>
              <Button testID={"env-up-"+i()} accessibilityLabel={tr("envUp")} disabled={i()===0}
                onPress={()=>model.move(i(),-1)} class="size-5 items-center justify-center hover:opacity-70 disabled:opacity-0 focus-visible:outline">
                <Image src={up} class="size-3.5 tint-primary" />
              </Button>
              <Button testID={"env-edit-"+i()} accessibilityLabel={tr("envEdit")} onPress={()=>model.edit(i())}
                class="size-5 items-center justify-center hover:opacity-70 focus-visible:outline">
                <Image src={edit} class="size-3.5 tint-primary" />
              </Button>
              <Delete index={i()} hidden={protectedEntry(entry().path)} accept={()=>model.remove(i())} />
            </View>
          </View>}
        </Each>
      </Scroll>
    </If>
    <If when={model.busy()}>
      <View testID="env-loading" class="absolute inset-0 items-center justify-center bg-card/90">
        <Glyph size={42} name="Loading" active spinning />
      </View>
    </If>
  </View>
}
