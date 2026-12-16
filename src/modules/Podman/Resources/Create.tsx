import { Image, Scroll, signal, Text, View } from "nsh"
import { Button, Combobox, Input } from "nsh/base"
import Arrow from "../../../../assets/icons/element-plus/ArrowRight.svg"
import { ChoiceField, IconButton, Toggle } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import { fail, notify } from "../../../core/Notification"
import { t } from "../../../lang"
import { label } from "../lang"
import { Action, copy, Field, field, guard, link, Modal } from "./Controls"
import { compose, initialForm, type Form, type Group, type Pair, type ResourceModel } from "./Model"

const prefix = "podman-container-"
const groups = {
  ports: ["podman.PortBind", "podman.ContainerPort", "podman.LocalPort"],
  volumes: ["podman.Volumes", "podman.ContainerDir", "podman.LocalDir"],
  env: ["common.label.containerEnvVars", "host.envVar", "tools.envValue"],
}
function Bindings(p: { kind: Group; rows: Pair[]; change(rows: Pair[]): void; model: ResourceModel }) {
  const kind = p.kind
  const [title, left, right] = groups[kind]
  const id = prefix + kind
  const env = kind === "env"
  let next = 0
  function edit(key: number, patch: Partial<Pair>) {
    p.change(p.rows.map((row) => (row.id === key ? { ...row, ...patch } : row)))
  }
  function add() {
    p.change([...p.rows, { id: next++, inside: "", outside: "" }])
  }
  return (
    <Field
      title={label(title)}
      extra={
        <Button
          class={link + " size-5 ml-2"}
          testID={id + "-add"}
          accessibilityLabel={label("common.action.add") + " " + label(title)}
          onPress={add}
        >
          <Image src={icon("Plus")} class="size-3.5 tint-primary" />
        </Button>
      }
    >
      <View class="gap-3">
        <Each of={p.rows} key={(row) => row.id}>
          {(row) => {
            const key = row().id
            const rowID = id + "-" + key
            return (
              <View class="flex-row items-center justify-between">
                <View
                  class={
                    env
                      ? "w-[140px] mr-3"
                      : "flex-1 flex-row min-w-0 items-center rounded border border-input h-8 px-2 gap-1 focus-within:border-primary"
                  }
                >
                  <If when={!env}>
                    <Text class="text-sm text-disabled">{label(left)}</Text>
                  </If>
                  <Input
                    testID={rowID + "-in"}
                    class={env ? field : "flex-1 min-w-0 text-sm text-dialog-foreground placeholder:text-disabled"}
                    accessibilityLabel={label(left)}
                    placeholder={label(left)}
                    value={row().inside}
                    onChange={(e) => edit(key, { inside: e.value })}
                  />
                </View>
                <If when={!env}>
                  <Text class="mx-3 text-sm text-dialog-foreground">→</Text>
                </If>
                <View
                  class={
                    "flex-1 flex-row min-w-0 items-center rounded border border-input h-8 px-2 gap-1 focus-within:border-primary" +
                    (kind === "volumes" ? " rounded-r-none" : "")
                  }
                >
                  <If when={!env}>
                    <Text class="text-sm text-disabled">{label(right)}</Text>
                  </If>
                  <Input
                    testID={rowID + "-out"}
                    class="flex-1 min-w-0 text-sm text-dialog-foreground placeholder:text-disabled"
                    accessibilityLabel={label(right)}
                    placeholder={label(right)}
                    value={row().outside}
                    onChange={(e) => edit(key, { outside: e.value })}
                  />
                </View>
                <If when={kind === "volumes"}>
                  <IconButton
                    fileTool
                    joined="last"
                    id={rowID + "-choose"}
                    name="folder"
                    label={label(right)}
                    onPress={() =>
                      void p.model
                        .choose("directory")
                        .then((path) => {
                          if (path) edit(key, { outside: path })
                        })
                        .catch(fail)
                    }
                  />
                </If>
                <Button
                  class={link + " size-5 ml-4"}
                  testID={rowID + "-delete"}
                  accessibilityLabel={label("common.action.delete") + " " + label(title)}
                  onPress={() => p.change(p.rows.filter((item) => item.id !== key))}
                >
                  <Image src={icon("Delete")} class="size-3.5 tint-foreground group-hover:tint-primary" />
                </Button>
              </View>
            )
          }}
        </Each>
      </View>
    </Field>
  )
}

export function Create(p: { model: ResourceModel; close(): void }) {
  const form = signal(initialForm()),
    busy = signal(false),
    preview = signal<string | null>(null)
  const current = guard(p.model)
  const update = (patch: Partial<Form>) => form.update((f) => ({ ...f, ...patch }))
  function generate() {
    try {
      return JSON.stringify(compose(form()))
    } catch (error) {
      notify(
        error instanceof Error && error.message === "network" ? "podmanResource.network" : "podmanResource.quotes",
        undefined,
        true,
      )
    }
  }
  async function submit(showPreview: boolean) {
    if (busy() || !current()) return
    const f = form()
    if (!showPreview) {
      if (!f.name.trim()) return notify("podman.podman.ContainerNameRequired", undefined, true)
      if (!f.image || !p.model.images().some((item) => item.id === f.image))
        return notify("podman.podman.ContainerImageRequired", undefined, true)
      if (!f.dir.trim())
        return notify(undefined, label("podman.ComposeFileSaveDir") + " " + label("podman.require"), true)
    }
    const json = generate()
    if (!json) return
    busy.set(true)
    try {
      if (showPreview) preview.set(await p.model.preview(json))
      else if (await p.model.create(f.dir, json)) p.close()
    } catch (e) {
      fail(e)
    } finally {
      busy.set(false)
    }
  }
  const options = () =>
    p.model.images().map((item) => ({ value: item.id, title: item.names.join(",") || item.id }))
  return (
    <>
      <Modal
        large
        id="podman-container"
        title={label("podman.Container") + label("common.action.add")}
        close={p.close}
        busy={busy()}
        confirm={() => void submit(false)}
      >
        <Scroll testID="podman-create-fields" class="flex-1 min-h-0 px-2">
          <View class="pt-2">
            <Field title={label("podman.ComposeFileSaveDir")} required>
              <View class="flex-row items-center">
                <Input
                  testID={prefix + "dir"}
                  class={field + " flex-1 rounded-r-none"}
                  accessibilityLabel={label("podman.ComposeFileSaveDir")}
                  value={form().dir}
                  onChange={(e) => update({ dir: e.value })}
                />
                <IconButton
                  fileTool
                  joined="last"
                  id={prefix + "choose"}
                  name="folder"
                  label={label("podman.ComposeFileSaveDir")}
                  onPress={() =>
                    void p.model
                      .choose("compose", "docker-compose.yml")
                      .then((path) => {
                        if (path) update({ dir: path })
                      })
                      .catch(fail)
                  }
                />
              </View>
            </Field>
            <Field title={label("common.label.name")} required>
              <Input
                testID={prefix + "name"}
                accessibilityLabel={label("common.label.name")}
                value={form().name}
                class={field}
                onChange={(e) => update({ name: e.value.slice(0, 32) })}
              />
            </Field>
            <Field title={label("common.label.image")} required>
              <Combobox
                testID={prefix + "image"}
                inputTestID={prefix + "image-input"}
                accessibilityLabel={label("common.label.image")}
                class="h-8 min-w-0 flex-row items-center rounded border border-input bg-dialog px-3 hover:border-disabled focus-within:border-primary"
                inputClass="flex-1 min-w-0 text-sm text-dialog-foreground placeholder:text-disabled"
                offset={12}
                popupClass="rounded border border-border bg-popover dark:bg-editor py-1.5 shadow-md"
                listClass="max-h-[260px]"
                itemClass="h-[34px] justify-center px-5 focus:bg-dropdown-focus"
                suffix={<Image src={Arrow} class="size-3.5 rotate-90 tint-disabled" />}
                items={options()}
                value={form().image ? [form().image] : []}
                placeholder={options().find((o) => o.value === form().image)?.title ?? t("podmanResource.select")}
                onChange={(e) => update({ image: e.value[0] ?? "" })}
                renderItem={(item) => <Text class="text-sm text-dialog-foreground">{item.title}</Text>}
              />
            </Field>
            <Field title={label("setup.module.command")}>
              <Input
                testID={prefix + "command"}
                accessibilityLabel={label("setup.module.command")}
                value={form().command}
                class={field}
                onChange={(e) => update({ command: e.value })}
              />
            </Field>
            <Field title={label("podman.CommandArgs")}>
              <Input
                testID={prefix + "args"}
                accessibilityLabel={label("podman.CommandArgs")}
                value={form().args}
                class={field}
                onChange={(e) => update({ args: e.value })}
              />
            </Field>
            <Bindings kind="ports" rows={form().ports} change={(ports) => update({ ports })} model={p.model} />
            <Bindings
              kind="volumes"
              rows={form().volumes}
              change={(volumes) => update({ volumes })}
              model={p.model}
            />
            <Bindings kind="env" rows={form().env} change={(env) => update({ env })} model={p.model} />
            <Field title={label("podman.NetworkMode")}>
              <ChoiceField
                fill
                dropdown
                id={prefix + "networkMode"}
                label={label("podman.NetworkMode")}
                value={form().networkMode}
                items={["bridge", "host", "none"].map((value) => ({ value, title: value }))}
                onChange={(networkMode) => update({ networkMode })}
              />
            </Field>
            <Field title={label("podman.NetworkName")}>
              <Input
                testID={prefix + "networkName"}
                accessibilityLabel={label("podman.NetworkName")}
                placeholder={label("podman.NetworkName")}
                value={form().networkName}
                class={field}
                onChange={(e) => update({ networkName: e.value })}
              />
            </Field>
            <Field title={label("podman.Interactive")}>
              <View class="h-8 justify-center items-start">
                <Toggle
                  preference
                  id={prefix + "interactive"}
                  label={label("podman.Interactive")}
                  checked={form().interactive}
                  onChange={() => update({ interactive: !form().interactive })}
                />
              </View>
            </Field>
            <Field title={label("podman.TTY")}>
              <View class="h-8 justify-center items-start">
                <Toggle
                  preference
                  id={prefix + "tty"}
                  label={label("podman.TTY")}
                  checked={form().tty}
                  onChange={() => update({ tty: !form().tty })}
                />
              </View>
            </Field>
            <Field title={label("podman.RestartPolicy")}>
              <ChoiceField
                fill
                dropdown
                id={prefix + "restart"}
                label={label("podman.RestartPolicy")}
                value={form().restart}
                items={["no", "on-failure", "always", "unless-stopped"].map((value) => ({ value, title: value }))}
                onChange={(restart) => update({ restart })}
              />
            </Field>
            <View class="items-start mb-[18px]">
              <Action
                primary
                id={prefix + "preview"}
                text={"Docker Compose " + label("common.action.preview")}
                disabled={busy()}
                press={() => void submit(true)}
              />
            </View>
          </View>
        </Scroll>
      </Modal>
      <If when={preview() !== null}>
        <Modal
          large
          preview
          id="podman-preview"
          title="Docker Compose"
          close={() => preview.set(null)}
          confirm={() => copy(preview() ?? "")}
        >
          <Scroll class="flex-1 min-h-0">
            <Text
              testID="podman-compose-yaml"
              class="font-mono text-sm text-dialog-foreground bg-muted p-4 rounded"
            >
              {preview() ?? ""}
            </Text>
          </Scroll>
        </Modal>
      </If>
    </>
  )
}
