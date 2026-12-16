import Warning from "../../../../assets/icons/element-plus/Warning.svg"
import { Image, List, signal, Text, View, type JSX } from "nsh"
import { Button, Input, Menu, MenuItem } from "nsh/base"
import { confirm, Tip } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import { fail, notify } from "../../../core/Notification"
import { label } from "../lang"
import type { Container, Image as ImageItem } from "../Wire"
import { Action, copy, field, guard, link, Modal, Spinner } from "./Controls"
import { Create } from "./Create"
import { ImageAdd } from "./ImageAdd"
import { Info } from "./Info"
import { formatBytes, tarName, type ResourceModel } from "./Model"
export type { ResourceModel } from "./Model"

type Task = ReturnType<ResourceModel["pending"]>[number]
type Panel = { model: ResourceModel }
type Resource = Container | ImageItem
const first = (item: Resource) => item.names[0] ?? item.id
const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const
const row = "h-[49px] shrink-0 flex-row border-b border-border"
const cell = "min-w-0 h-full justify-center px-3 border-r border-border "
const last = "h-full w-[100px] items-center justify-center"

function Head(p: { title: string; size?: string; center?: boolean }) {
  return (
    <View class={p.size === "last" ? last : cell + (p.size ?? "flex-1") + (p.center ? " items-center" : "")}>
      <Text style={clip} class="text-sm font-semibold text-muted-foreground">
        {label(p.title)}
      </Text>
    </View>
  )
}
function Table(p: { images?: boolean; empty: boolean; children: JSX.Element }) {
  return (
    <View class="flex-1 min-h-0 w-full overflow-hidden border-t border-x border-border">
      <View class={row}>
        <If
          when={p.images}
          else={
            <>
              <Head title="podman.Container" />
              <Head title="common.label.image" />
              <Head title="common.label.status" size="w-[110px]" center />
            </>
          }
        >
          <Head title="common.label.image" />
          <Head title="common.label.size" size="w-[120px]" />
          <Head title="common.label.createdTime" size="w-[170px]" />
        </If>
        <Head title="common.label.action" size="last" />
      </View>
      <If when={p.empty} else={p.children}>
        <View class="flex-1 items-center justify-center">
          <Text class="text-sm text-muted-foreground">{label("empty")}</Text>
        </View>
      </If>
    </View>
  )
}
function Name(p: { value: string; tip?: string }) {
  return (
    <Button
      tooltip={<Tip text={p.tip || p.value} />}
      accessibilityLabel={p.value}
      onPress={() => copy(p.value)}
      class={cell + "flex-1 group focus-visible:outline"}
    >
      <Text class="text-sm text-dialog-foreground group-hover:text-warning" style={clip}>
        {p.value}
      </Text>
    </Button>
  )
}
const titles = {
  start: "podman.StartWithTerminal",
  stop: "podman.StopWithTerminal",
  info: "base.info",
  logs: "base.log",
  exec: "podman.ExecCommand",
  exportContainer: "base.export",
  commit: "podman.CommitToImage",
  remove: "common.action.delete",
  exportImage: "base.export",
  rename: "podman.Rename",
  removeImage: "common.action.delete",
}
type Operation = keyof typeof titles
function More(p: {
  prefix: string
  item: Resource
  actions: Operation[]
  choose(action: Operation): void
  disabled?: boolean
}) {
  return (
    <Menu
      placement="bottom"
      align="center"
      offset={12}
      popupClass="rounded border border-border bg-popover dark:bg-editor shadow-md py-[5px]"
      trigger={
        <Button
          testID={p.prefix + "menu-" + p.item.id}
          disabled={p.disabled}
          accessibilityLabel={label("common.label.action") + " " + first(p.item)}
          class={link + " size-[22px]"}
        >
          <Image src={icon("more1")} class="size-[22px] tint-foreground group-hover:tint-primary" />
        </Button>
      }
    >
      <Each of={p.actions} key={(action) => action}>
        {(action) => (
          <MenuItem
            testID={p.prefix + action()}
            class="h-8 justify-center px-[15px] hover:bg-dropdown-focus focus:bg-dropdown-focus"
            onSelect={() => p.choose(action())}
          >
            <Text class="text-sm text-dialog-foreground">{label(titles[action()])}</Text>
          </MenuItem>
        )}
      </Each>
    </Menu>
  )
}
async function remove(model: ResourceModel, item: Resource, action: "remove" | "removeImage") {
  const id = item.id,
    current = guard(model)
  if (model.busy(id)) return
  if (
    (await confirm(
      label("host.warning"),
      label(action === "remove" ? "podman.removeContainerTips" : "podman.removeImageTips"),
    )) &&
    current() &&
    !model.busy(id)
  )
    await model.action(action, id)
}
async function choose(model: ResourceModel, action: "load" | "exportContainer" | "exportImage", item?: Resource) {
  const current = guard(model)
  const path = item ? await model.choose("save", tarName(item)) : await model.choose("load")
  if (path && current()) await model.task(action, item?.id ?? "", path)
}

function Prompt(p: Panel & { item: Resource; commit?: boolean; close(): void }) {
  const value = signal(first(p.item) + (p.commit ? ":latest" : "")),
    current = guard(p.model)
  const id = p.item.id
  function submit() {
    const name = value().trim()
    if (!name) return notify(undefined, label("podman.ImageName") + " " + label("podman.require"), true)
    if (!current()) return
    p.close()
    void p.model.task(p.commit ? "commit" : "rename", id, name).catch(fail)
  }
  return (
    <Modal
      id={p.commit ? "podman-commit" : "podman-rename"}
      title={p.commit ? label("podman.CommitToImage") : ""}
      prompt
      close={p.close}
      confirm={submit}
    >
      <Text class="text-sm text-dialog-foreground mb-2">{label("podman.ImageName")}</Text>
      <Input
        testID="podman-prompt-name"
        accessibilityLabel={label("podman.ImageName")}
        class={field}
        value={value()}
        onChange={(e) => value.set(e.value)}
      />
    </Modal>
  )
}
function Executing(p: Panel & { task: Task }) {
  return (
    <Button
      class={link + " h-8"}
      testID={"podman-executing-" + p.task.id}
      accessibilityLabel={label("base.executing")}
      onPress={() => p.model.reopen(p.task.id)}
    >
      <Text class="text-sm text-warning">{label("base.executing")}</Text>
    </Button>
  )
}

export function ImagePanel(p: Panel) {
  const model = p.model
  const add = signal(false),
    rename = signal<ImageItem | null>(null)
  const load = () => model.pending().find((t) => t.action === "load")
  const pulls = () => model.pending().filter((t) => t.action === "pull")
  const task = (id: string) =>
    model.pending().find((t) => t.resource === id && (t.action === "rename" || t.action === "exportImage"))
  function importFile() {
    const existing = load()
    if (existing) model.reopen(existing.id)
    else void choose(model, "load").catch(fail)
  }
  function handle(item: ImageItem, action: Operation) {
    if (model.busy(item.id)) return
    if (action === "exportImage") void choose(model, action, item).catch(fail)
    if (action === "removeImage") void remove(model, item, action).catch(fail)
    if (action === "rename") rename.set(item)
  }
  return (
    <View class="w-full h-full overflow-hidden gap-2 items-start">
      <View class="flex-row items-center gap-3">
        <Action small id="podman-image-add" text={label("common.action.add")} press={() => add.set(true)} />
        <Action small id="podman-image-import" text={label("base.import")} press={importFile} loading={!!load()} />
      </View>
      <Table images empty={!model.images().length && !pulls().length}>
        <Each of={pulls()} key={(t) => t.id}>
          {(pending) => (
            <View class={row}>
              <Name value={pending().label} />
              <View class={cell + "w-[120px]"}>
                <Spinner />
              </View>
              <View class={cell + "w-[170px]"} />
              <View class={last}>
                <Executing task={pending()} model={model} />
              </View>
            </View>
          )}
        </Each>
        <List
          class="flex-1 min-h-0"
          accessibilityLabel={label("common.label.image")}
          each={model.images()}
          estimatedItemSize={49}
          keyExtractor={(item) => item.id}
        >
          {(item) => (
            <View class={row + " hover:bg-dropdown-focus"}>
              <Name value={first(item())} tip={item().names.join(", ")} />
              <View class={cell + "w-[120px]"}>
                <Text class="text-sm text-dialog-foreground" style={clip}>
                  {formatBytes(item().size)}
                </Text>
              </View>
              <View class={cell + "w-[170px]"}>
                <Text class="text-sm text-dialog-foreground" style={clip}>
                  {item().created}
                </Text>
              </View>
              <View class={last}>
                <If
                  when={task(item().id)}
                  else={
                    <More
                      prefix="podman-image-"
                      item={item()}
                      actions={["exportImage", "rename", "removeImage"]}
                      disabled={model.busy(item().id)}
                      choose={(action) => handle(item(), action)}
                    />
                  }
                >
                  {(pending) => <Executing task={pending()} model={model} />}
                </If>
              </View>
            </View>
          )}
        </List>
      </Table>
      <If when={add()}>
        <ImageAdd model={model} close={() => add.set(false)} />
      </If>
      <If when={rename()}>{(item) => <Prompt model={model} item={item()} close={() => rename.set(null)} />}</If>
    </View>
  )
}

function Status(p: Panel & { item: Container }) {
  const error = () => p.model.statusError?.(p.item.id)
  const action = () => (p.item.running ? "stop" : "start")
  return (
    <View class={cell + "w-[110px] items-center"}>
      <If
        when={error()}
        else={
          <If
            when={p.model.busy(p.item.id)}
            else={
              <Button
                testID={"podman-container-toggle-" + p.item.id}
                accessibilityLabel={label("common.action." + action())}
                class={link + " size-[21px]"}
                onPress={() => void p.model.action(action(), p.item.id).catch(fail)}
              >
                <Image
                  src={icon(p.item.running ? "stop2" : "play")}
                  class={
                    "size-[21px] group-hover:tint-primary " + (p.item.running ? "tint-success" : "tint-foreground")
                  }
                />
              </Button>
            }
          >
            <Spinner />
          </If>
        }
      >
        <Button tooltip={<Tip text={error() ?? ""} />} class={link + " size-[21px]"}
          onPress={() => void p.model.action(action(), p.item.id).catch(fail)}>
          <Image src={Warning} class="size-[21px] tint-warning" />
        </Button>
      </If>
    </View>
  )
}

export function ContainerPanel(p: Panel) {
  const model = p.model
  const add = signal(false),
    info = signal<Container | null>(null),
    commit = signal<Container | null>(null)
  const creating = () => model.pending().find((t) => t.action === "create")
  function open() {
    const pending = creating()
    if (pending) model.reopen(pending.id)
    else add.set(true)
  }
  function handle(item: Container, action: Operation) {
    const pending = model.pending().find((t) => t.resource === item.id && t.action === action)
    if (pending) return model.reopen(pending.id)
    switch (action) {
      case "info":
        info.set(item)
        break
      case "commit":
        commit.set(item)
        break
      case "exportContainer":
        void choose(model, action, item).catch(fail)
        break
      case "remove":
        void remove(model, item, action).catch(fail)
        break
      case "start":
      case "stop":
      case "logs":
      case "exec":
        void model.task(action, item.id).catch(fail)
        break
    }
  }
  return (
    <View class="w-full h-full overflow-hidden gap-2 items-start">
      <Action
        small
        id="podman-container-add"
        text={label("common.action.add")}
        loading={!!creating()}
        press={open}
      />
      <Table empty={!model.containers().length}>
        <List
          class="flex-1 min-h-0"
          accessibilityLabel={label("podman.Container")}
          each={model.containers()}
          estimatedItemSize={49}
          keyExtractor={(item) => item.id}
        >
          {(item) => (
            <View class={row + " hover:bg-dropdown-focus"}>
              <Name value={first(item())} tip={item().names.join(", ")} />
              <Name value={item().image} />
              <Status model={model} item={item()} />
              <View class={last}>
                <More
                  prefix="podman-container-"
                  item={item()}
                  actions={[
                    item().running ? "stop" : "start",
                    "info",
                    "logs",
                    "exec",
                    "exportContainer",
                    "commit",
                    "remove",
                  ]}
                  choose={(action) => handle(item(), action)}
                />
              </View>
            </View>
          )}
        </List>
      </Table>
      <If when={add()}>
        <Create model={model} close={() => add.set(false)} />
      </If>
      <If when={info()}>{(item) => <Info model={model} item={item()} close={() => info.set(null)} />}</If>
      <If when={commit()}>
        {(item) => <Prompt commit model={model} item={item()} close={() => commit.set(null)} />}
      </If>
    </View>
  )
}
