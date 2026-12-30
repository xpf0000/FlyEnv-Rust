import { reduceMotion, Scroll, Text, View, windowSize, type ViewRef } from "nsh"
import { Dialog, Radio, RadioGroup } from "nsh/base"
import type { WindowsElevationMethod as Method } from "../../bridge"
import { locale } from "../../lang"
import { MessageLayer } from "../UI/MessageLayer"
import { HelperButton, HelperClose, HelperTip, HelperTitle } from "./Index"
import { label } from "./lang"
import { privilegeError, windowsPrivilege, type WindowsController } from "./WindowsController"
import type { WindowsPrivilegeChoice as Choice } from "./Reason"

const methods = ["uac","helper"] as const
const title = (key: Method) => label(key === "uac" ? "windowsElevationUac" : "windowsElevationHelper")
const description = (key: Method) => label("windowsPrivilege." + key + "Description")
const privilege = (key:string) => label("windowsPrivilege." + key)

export function WindowsSettings(p: {controller?:WindowsController}) {
  const owner = p.controller ?? windowsPrivilege
  const anchors: Partial<Record<Method, ViewRef>> = {}
  // At the native default width the CJK fallback fits an extra ideograph
  // in the status line. Match the original advance without forcing a font.
  const spacing = () => locale() === "zh-CN" ? 0.3 : 0
  return <View testID="helper-windows-settings" class="flex-row items-start gap-[30px]">
    <View class="flex-1 min-w-0">
      <HelperTitle heading={label("windowsElevationMethod")} tip={label("windowsElevationMethodTips")} />
      <View class="rounded-lg bg-helper-panel items-start gap-[14px] p-5">
        <View class="flex-row flex-wrap items-center gap-3 w-full min-w-0">
          <RadioGroup axis="horizontal" class="flex-row flex-wrap min-w-0" accessibilityLabel={label("windowsElevationMethod")}>
            <Each of={methods} key={value => value}>
              {item => <Radio ref={view => { anchors[item()] = view }} testID={"helper-method-" + item()} accessibilityLabel={title(item())}
                disabled={owner.busy()} checked={owner.method() === item()}
                tooltip={<HelperTip text={description(item())} anchor={() => anchors[item()]} />}
                class={"group px-[14px] py-[7px] border items-center justify-center focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50 " +
                  (item() === "uac" ? "rounded-l " : "rounded-r -ml-px ") +
                  (owner.method() === item() ? "bg-primary border-primary" : "bg-onboarding-card border-form-border")}
                onChange={() => { if (owner.method() !== item()) void owner.select(item()).catch(privilegeError) }}>
                <Text class={"text-sm font-medium " + (owner.method() === item() ? "text-primary-foreground" : "text-dialog-foreground group-hover:text-primary")}
                  style={{lineHeight:21,letterSpacing:item() === "helper" ? spacing() : 0}}>{title(item())}</Text>
              </Radio>}
            </Each>
          </RadioGroup>
          <If when={owner.method() === "helper" && !owner.state().elevated}>
            <HelperButton id="helper-fix" text={label("flyenvHelperBtn")} loading={owner.busy()}
              press={() => void owner.select("helper").catch(privilegeError)} />
          </If>
          <If when={owner.method() === "uac"}>
            <HelperButton id="helper-disable" text={privilege("disableHelper")} tip={privilege("disableHelperTips")}
              loading={owner.busy()} press={() => void owner.disable().catch(privilegeError)} />
          </If>
        </View>
        <If when={owner.state().elevated || !owner.method()}>
          <View class="flex-row w-full">
            <Text testID="helper-method-status" class="shrink min-w-0 text-xs font-normal text-helper-secondary"
              style={{lineHeight:19.2,letterSpacing:spacing()}}>
              {privilege(owner.state().elevated ? "elevated" : "unselected")}
            </Text>
          </View>
        </If>
      </View>
    </View>
    <View class="flex-1 min-w-0" />
  </View>
}

const operations = new Set([
  "writeFileByRoot","writeBufferBase64ByRoot","readFileByRoot","rm","installFlyEnvPowerShellIntegration",
  "ensureFlyEnvDataDirectory","setSystemPath","setSystemEnv","setAutoStartWin","sslAddTrustedCert","kill",
  "killPorts","dnsRefresh","getSystemPath","getPortPids","processListWin","sslFindCertificate","ready",
])
function operationName(value:string) {
  const name = value.split("/").pop() ?? ""
  return privilege(operations.has(name) ? "operations." + name : "operation")
}

// NSH rounds paragraph heights up. Remove the trailing fraction so the
// 1.6 line spacing does not accumulate extra space between short labels.
const choiceText = {lineHeight:22.4,marginBottom:-0.6}
const choiceDetail = {lineHeight:19.2,marginBottom:-0.8}

function ChoiceDialog(p:{ owner:WindowsController, value:Choice }) {
  const cancel = () => void p.owner.cancel(p.value.id).catch(privilegeError)
  const select = (method:Method) => void p.owner.select(method,p.value.id).catch(privilegeError)
  const loading = () => p.owner.busy()
  return <Dialog open testID="helper-choice" accessibilityLabel={privilege("title")}
    closeOnBackdropPress={false} closeOnEscape={!loading()} animation={reduceMotion() ? "none" : "fade"}
    onOpenChange={event => { if (!event.open) cancel() }}
    class="m-auto bg-form-surface rounded p-4 shadow-lg" backdropClass="bg-black/50"
    style={{width:Math.min(640,windowSize().width-32),height:Math.min(windowSize().height*.8,windowSize().height-32)}}>
    <View class="h-[40.5px] shrink-0">
      <Text class="text-lg font-normal text-foreground dark:text-form-line" style={{lineHeight:25}}>{privilege("title")}</Text>
      <HelperClose id="helper-choice-close" close={cancel} />
    </View>
    <Scroll testID="helper-choice-body" class="flex-1 min-h-0 min-w-0">
      <View class="pr-2.5">
        <View testID="helper-choice-reason" class="border-l-2 border-helper-choice-line pl-3 py-1">
          <Text testID="helper-choice-description" class="text-sm font-normal text-foreground dark:text-form-line" style={choiceText}>
            {label("windowsPrivilege.description",{operation:operationName(p.value.operation)})}
          </Text>
          <If when={!!p.value.reason?.items.length}>
            <Text class="mt-3 text-xs font-medium text-muted-foreground dark:text-form-line" style={choiceDetail}>{privilege("detailsTitle")}</Text>
            <View class="mt-2 gap-2.5">
              <Each of={p.value.reason?.items ?? []} key={(_,index) => index}>
                {entry => <View class="min-w-0">
                  <Text class="text-sm font-normal text-foreground dark:text-form-line" style={choiceText}>{privilege("operations." + entry().kind)}</Text>
                  <If when={!!entry().target}>
                    <Text class="text-xs font-normal font-mono select-text text-foreground dark:text-form-line" style={choiceDetail}>{entry().target}</Text>
                  </If>
                </View>}
              </Each>
            </View>
            <If when={!!p.value.reason?.omitted}>
              <Text class="mt-2 text-sm text-muted-foreground dark:text-form-line">{label("windowsPrivilege.detailsMore",{count:p.value.reason?.omitted ?? 0})}</Text>
            </If>
          </If>
        </View>
        <Each of={methods} key={value=>value}>
          {item => <View testID={"helper-choice-card-" + item()}
            class={"gap-2 p-4 rounded-lg border border-helper-choice-line bg-form-surface dark:bg-helper-panel " + (item() === "uac" ? "mt-4" : "mt-3")}>
            <Text class="text-sm font-bold text-foreground dark:text-form-line" style={choiceText}>{title(item())}</Text>
            <Text class="text-sm font-normal text-foreground dark:text-form-line" style={choiceText}>{description(item())}</Text>
          </View>}
        </Each>
        <Text testID="helper-choice-hint" class="mt-3 text-sm text-muted-foreground dark:text-form-line" style={{lineHeight:20}}>{privilege("settingsHint")}</Text>
      </View>
    </Scroll>
    <View class="flex-row flex-wrap justify-end gap-2 pt-4 shrink-0">
      <HelperButton id="helper-choice-cancel" text={label("cancel")} loading={loading()} press={cancel} />
      <HelperButton id="helper-choice-helper" text={privilege("useHelper")} loading={loading()} press={() => select("helper")} />
      <HelperButton id="helper-choice-uac" text={privilege("useUac")} loading={loading()} press={() => select("uac")} />
    </View>
    <MessageLayer modal />
  </Dialog>
}
export function WindowsChoice(p: {controller?:WindowsController}) {
  const owner = p.controller ?? windowsPrivilege
  return <If when={!!owner.choice()}><ChoiceDialog owner={owner} value={owner.choice()!} /></If>
}
