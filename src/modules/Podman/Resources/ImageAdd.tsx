import { computed, Image, List, signal, Text, View } from "nsh"
import { Button, Input, Popover } from "nsh/base"
import Arrow from "../../../../assets/icons/element-plus/ArrowRight.svg"
import { fail, notify } from "../../../core/Notification"
import { t } from "../../../lang"
import { Mirror } from "../Builder/Fields"
import { label } from "../lang"
import { Field, field, guard, Modal } from "./Controls"
import { presets, pullName, versions, type ResourceModel } from "./Model"

type Option = { title: string; value: string }
function Column(p: {
  options: Option[]
  id: string
  selected?: string
  last?: boolean
  choose(value: string): void
}) {
  return (
    <List
      class={"h-[204px] py-1.5 " + (p.last ? "w-[240px]" : "w-[210px] border-r border-border")}
      each={p.options}
      estimatedItemSize={34}
      accessibilityLabel={label("podman.PresetModule")}
      keyExtractor={(entry) => entry.value}
    >
      {(entry) => (
        <Button
          testID={p.id + entry().value}
          accessibilityLabel={entry().title}
          class="h-[34px] shrink-0 flex-row items-center justify-between gap-3 px-4 hover:bg-dropdown-focus focus-visible:bg-dropdown-focus"
          onPress={() => p.choose(entry().value)}
        >
          <Text class={"text-sm " + (p.selected === entry().value ? "text-primary" : "text-dialog-foreground")}>
            {entry().title}
          </Text>
          <If when={!p.last}>
            <Image src={Arrow} class="size-3 tint-disabled" />
          </If>
        </Button>
      )}
    </List>
  )
}

function Preset(p: { model: ResourceModel; choose(value: string): void }) {
  const open = signal(false),
    query = signal(""),
    group = signal(""),
    image = signal(""),
    tag = signal("")
  const images = () => presets.find((item) => item.group === group())?.items ?? []
  const matches = computed(() => {
    const q = query().trim().toLowerCase()
    if (!q) return []
    const result: Option[] = []
    for (const { group, items } of presets)
      for (const item of items) {
        for (const v of versions(item.image, p.model.tags())) {
          const title = [label("aside." + group), item.name, v.tag].join(" / ")
          if ((title + " " + v.value).toLowerCase().includes(q)) result.push({ title, value: v.value })
        }
      }
    return result
  })
  function pick(value: string) {
    tag.set(value.substring(value.lastIndexOf(":") + 1).replace(/-fpm$/, ""))
    p.choose(value)
    query.set("")
    open.set(false)
  }
  return (
    <Popover
      open={open()}
      onOpenChange={(e) => {
        open.set(e.open)
        if (!e.open) query.set("")
      }}
      placement="bottom"
      align="start"
      offset={8}
      popupClass="rounded border border-border bg-popover dark:bg-editor shadow-md"
      trigger={
        <Button
          testID="podman-image-preset"
          accessibilityLabel={label("podman.PresetModule")}
          class="h-8 flex-row items-center justify-between px-[10px] rounded border border-input focus-visible:border-primary"
        >
          <Text class={"text-sm " + (tag() ? "text-dialog-foreground" : "text-disabled")}>
            {tag() || t("podmanResource.select")}
          </Text>
          <Image src={Arrow} class="size-3.5 rotate-90 tint-disabled" />
        </Button>
      }
    >
      <Input
        testID="podman-image-search"
        accessibilityLabel={label("podman.PresetModule")}
        class={field + " min-w-[240px]"}
        value={query()}
        placeholder={t("podmanResource.select")}
        onChange={(e) => query.set(e.value)}
      />
      <If
        when={!!query().trim()}
        else={
          <View class="flex-row">
            <Column
              id="podman-group-"
              options={presets.map(({ group }) => ({ value: group, title: label("aside." + group) }))}
              selected={group()}
              choose={(value) => {
                group.set(value)
                image.set("")
              }}
            />
            <If when={group()}>
              <Column
                id="podman-module-"
                options={images().map((item) => ({ title: item.name, value: item.image }))}
                selected={image()}
                choose={(value) => image.set(value)}
              />
            </If>
            <If when={image()}>
              <Column
                last
                id="podman-tag-"
                options={versions(image(), p.model.tags()).map((v) => ({ title: v.tag, value: v.value }))}
                choose={pick}
              />
            </If>
          </View>
        }
      >
        <Column last id="podman-match-" options={matches()} choose={pick} />
      </If>
    </Popover>
  )
}

export function ImageAdd(p: { model: ResourceModel; close(): void }) {
  const name = signal(""),
    mirror = signal("")
  const current = guard(p.model)
  function submit() {
    if (!name().trim()) return notify(undefined, label("common.label.image") + " " + label("podman.require"), true)
    if (!current()) return
    const value = pullName(mirror(), name())
    p.close()
    void p.model.task("pull", "", value).catch(fail)
  }
  return (
    <Modal
      id="podman-image"
      title={label("common.label.image") + label("common.action.add")}
      close={p.close}
      confirm={submit}
    >
      <View class="px-[10px] pt-[14px] pb-1">
        <Field title={label("podman.PresetModule")}>
          <Preset model={p.model} choose={(value) => name.set(value)} />
        </Field>
        <Field title={label("podman.DockerImageMirror")}>
          <Mirror
            id="podman-image-mirror"
            items={p.model.mirrors()}
            value={mirror()}
            change={(v) => mirror.set(v)}
          />
        </Field>
        <Field required title={label("common.label.image")}>
          <Input
            class={field}
            testID="podman-image-name"
            accessibilityLabel={label("common.label.image")}
            placeholder={label("podman.NamePlaceholder")}
            value={name()}
            onChange={(e) => name.set(e.value)}
          />
        </Field>
      </View>
    </Modal>
  )
}
