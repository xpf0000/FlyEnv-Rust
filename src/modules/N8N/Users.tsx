import { FlyEnv } from "flyenv-native"
import { cleanup, Image, List, reduceMotion, signal, Text, untracked, View } from "nsh"
import { Button, Input, Menu, MenuItem } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { panel } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { t } from "../../lang"
import More from "../../../assets/icons/element-plus/MoreFilled.svg"
import { ScanResults, UserButton, UserEditor } from "./UserDialog"
import { userText as label } from "./UserLang"
import { createUserModel, rowActions, userStatus, type UserModel } from "./UserState"
import type { Operations, User } from "./Wire"

const commands = { name: "changeName", password: "resetPassword", role: "changeRole", delete: "delete" }

function UserMenu(p: { model: UserModel; row: User; openFor: string; setOpen(id: string): void }) {
  const model = p.model
  return <Menu open={p.openFor === p.row.id} onOpenChange={e => p.setOpen(e.open ? p.row.id : "")}
    placement="bottom" align="center" offset={12}
    popupClass={"rounded border border-border bg-popover dark:bg-editor shadow-md py-[5px]" + (reduceMotion() ? "" : " transition-opacity duration-150")}
    popupStartingClass={reduceMotion() ? "" : "opacity-0"} popupEndingClass={reduceMotion() ? "" : "opacity-0"}
    trigger={<Button testID={"n8n-users-more-" + encodeURIComponent(p.row.id)} disabled={model.blocked()}
      class="size-5 items-center justify-center hover:opacity-80 active:opacity-70 focus-visible:outline"
      accessibilityLabel={label("usersActions") + " · " + p.row.email}>
      <Image src={More} class="size-3 tint-primary" />
    </Button>}>
    <Each of={rowActions(p.row)} key={action => action}>{action => {
      const command = action()
      const name = () => command === "disabled" ? p.row.disabled ? "enable" : "disable" : commands[command]
      return <MenuItem testID={"n8n-users-action-" + command} accessibilityLabel={label(name())}
        disabled={model.blocked()} class="h-8 justify-center px-[15px] hover:bg-dropdown-focus focus:bg-dropdown-focus"
        onSelect={() => {
          if (command === "disabled") void model.toggle(p.row)
          else model.open(command, p.row)
        }}>
        <Text class={command === "delete" ? "text-sm text-error-label" : "text-sm text-dialog-foreground"}>{label(name())}</Text>
      </MenuItem>
    }}</Each>
  </Menu>
}

function Status(p: { row: User }) {
  const state = () => userStatus(p.row)
  return <View class={"self-start h-5 justify-center px-[5px] border rounded " +
    (p.row.disabled ? "border-disabled/20 bg-disabled/10" : p.row.isPending
      ? "border-brew-warning/20 bg-brew-warning/10" : "border-success/20 bg-success-alert")}>
    <Text class={"text-xs " + (p.row.disabled ? "text-disabled" : p.row.isPending ? "text-brew-warning" : "text-success")}>
      {label(state())}
    </Text>
  </View>
}

const cell = "justify-center min-w-0 px-3 border-r border-border/60"
const heading = "text-sm font-semibold text-muted-foreground leading-[32.2px]"
const content = "text-sm text-dialog-foreground leading-[32.2px] py-2"

function TableRow(p: { model: UserModel; row?: User; openFor: string; setOpen(id: string): void }) {
  const role = () => p.row?.roleSlug === "global:owner" ? "usersRoleOwner"
    : p.row?.roleSlug === "global:admin" ? "usersRoleAdmin" : "usersRoleMember"
  return <View class={"flex-row min-h-[49.2px] border-b border-border/60" + (p.row ? " hover:bg-accent" : "")}>
    <View class={cell} style={{ flexBasis: 0, flexGrow: 3 }}>
      <Text class={p.row ? content : heading}>{p.row ? (p.row.firstName + " " + p.row.lastName).trim() : label("name")}</Text>
    </View>
    <View class={cell} style={{ flexBasis: 0, flexGrow: 4 }}>
      <Text class={p.row ? content : heading}>{p.row ? p.row.email : label("usersEmail")}</Text>
    </View>
    <View class={cell + " w-[120px] shrink-0"}>
      <Text class={p.row ? content : heading}>{label(p.row ? role() : "usersRole")}</Text>
    </View>
    <View class={cell + " w-[100px] shrink-0"}>
      <If when={p.row} else={<Text class={heading}>{label("status")}</Text>}>
        <Status row={p.row!} />
      </If>
    </View>
    <View class="shrink-0 w-20 justify-center items-center">
      <If when={p.row} else={<Text class={heading}>{label("usersActions")}</Text>}>
        <UserMenu row={p.row!} model={p.model} openFor={p.openFor} setOpen={p.setOpen} />
      </If>
    </View>
  </View>
}

function Users(p: { model: UserModel }) {
  const model = p.model
  const openFor = signal("")
  const changing = () => !!model.picking() || model.writing()
  untracked(() => model.mount())
  cleanup(model.unmount)
  return <>
    <View testID="n8n-users" class={panel + " shadow-md"}>
      <View class="shrink-0 px-3 py-3.5 border-b border-border">
        <View class="flex-row items-center gap-3 h-[30px]">
          <Text class="text-sm font-medium text-foreground">{label("usersDataDir")}</Text>
          <Input testID="n8n-users-dir" readonly accessibilityLabel={label("usersDataDir")} value={model.directory()}
            class="h-6 min-w-0 flex-1 border rounded border-form-border px-2 text-xs text-dialog-foreground" />
          <UserButton size="small" id="scan" text={label("usersDataDirScan")} disabled={changing()}
            loading={model.picking() === "scan"} press={() => void model.pick("scan")} />
          <View class="ml-3">
            <UserButton size="small" id="choose" text={label("usersDataDirChange")} disabled={changing()}
              loading={model.picking() === "choose"} press={() => void model.pick("choose")} />
          </View>
        </View>
      </View>
      <View class="flex-1 min-h-0 overflow-hidden p-5">
        <View class="flex-row items-center gap-2 mb-4 shrink-0">
          <UserButton id="refresh" text={label("refresh")} loading={model.loading()}
            disabled={changing()} press={() => void model.refresh()} />
          <View class="ml-3">
            <UserButton id="create" text={label("usersAddUser")} tone="primary" disabled={model.blocked()}
              press={() => model.open("create")} />
          </View>
          <View class="ml-3">
            <UserButton id="owner" text={label("changeOwnerPassword")} disabled={model.blocked()}
              press={() => model.open("ownerPassword")} />
          </View>
        </View>
        <View class="flex-1 min-h-0 overflow-hidden border-t border-x border-border/60">
          <TableRow model={model} openFor="" setOpen={openFor.set} />
          <If when={model.rows().length} else={
            <If when={!model.loading()}>
              <View testID="n8n-users-empty" class="h-[60px] items-center justify-center">
                <Text class="text-sm text-muted-foreground">{label(model.failed() ? "usersLoadFailed" : "empty")}</Text>
              </View>
            </If>
          }>
            <List testID="n8n-users-list" class="flex-1 min-h-0" each={model.rows()} keyExtractor={user => user.id}
              estimatedItemSize={49.2} accessibilityLabel={label("usersTab")}>
              {row => <TableRow model={model} row={row()} openFor={openFor()} setOpen={openFor.set} />}
            </List>
          </If>
          <If when={model.loading()}>
            <View testID="n8n-users-loading" class="absolute inset-0 items-center justify-center bg-card/80" accessibilityState={{ busy: true }}>
              <Image src={icon("Loading")} class={"size-10 tint-primary" + (reduceMotion() ? "" : " animate-spin")} accessibilityLabel={t("loading")} />
            </View>
          </If>
        </View>
      </View>
    </View>
    <If when={model.choices().length}><ScanResults model={model} /></If>
    <If when={model.editor()}>{form => <UserEditor model={model} form={form()} />}</If>
  </>
}

export function createUsers(current: () => boolean, externalChange: () => void) {
  const client = new ModuleClient<Installation, Operations>("n8n")
  const model = createUserModel(client, current, () => FlyEnv.chooseServiceDataDirectory("n8n", ""), externalChange)
  return { page: () => <Users model={model} />, inUse: model.inUse, dispose: model.dispose }
}
