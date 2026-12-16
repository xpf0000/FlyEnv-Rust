import { cleanup, computed, effect, signal, Text, View, type JSX } from "nsh"
import { Combobox, Input } from "nsh/base"
import { Action, ChoiceField, IconButton, Toggle } from "../../../components/UI"
import { registerMessages, t } from "../../../lang"
import { label } from "../lang"
import { recipes, type ModuleName } from "./Catalog"
import type { Base, BuilderApi, Form } from "./Model"

registerMessages("podmanBuilder", {
  MONGO_INITDB_ROOT_USERNAME: ["Root User", "根用户"],
  MONGO_INITDB_ROOT_PASSWORD: ["Root Password", "根用户密码"],
  MONGO_INITDB_DATABASE: ["Database", "数据库"],
  POSTGRES_USER: ["Database User", "数据库用户"],
  POSTGRES_PASSWORD: ["Database Password", "数据库密码"],
  POSTGRES_DB: ["Database", "数据库"],
  RABBITMQ_DEFAULT_USER: ["Default User", "默认用户"],
  RABBITMQ_DEFAULT_PASS: ["Default Password", "默认密码"],
  REDIS_PASSWORD: ["Password", "密码"],
  MEILI_MASTER_KEY: ["Password", "密码"],
})

const field =
  "min-w-0 rounded border border-input bg-card px-[10px] text-sm text-dialog-foreground placeholder:text-disabled hover:border-disabled focus:border-primary disabled:opacity-50 "
const combo =
  "h-8 min-w-0 flex-row items-center rounded border border-input bg-card px-3 hover:border-disabled focus-within:border-primary"
const popup = "rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md"
const itemClass = "h-[34px] justify-center px-5 focus:bg-dropdown-focus"
const inputClass = "flex-1 min-w-0 text-sm text-dialog-foreground placeholder:text-disabled"

function Row(p: { title: string; required?: boolean; children: JSX.Element }) {
  return (
    <View class="mb-[18px] shrink-0">
      <View class="h-[22px] mb-2 flex-row items-center gap-1">
        <If when={!!p.required}>
          <Text class="text-sm text-error-label">*</Text>
        </If>
        <Text class="text-sm text-dialog-foreground">{p.title}</Text>
      </View>
      {p.children}
    </View>
  )
}

function Path(p: {
  id: string
  title: string
  value: string
  change: (value: string) => void
  choose: () => void
  required?: boolean
}) {
  return (
    <Row title={p.title} required={p.required}>
      <View class="flex-row items-center">
        <Input
          testID={p.id}
          class={field + "h-8 flex-1 rounded-r-none"}
          accessibilityLabel={p.title}
          value={p.value}
          onChange={(e) => p.change(e.value)}
        />
        <IconButton
          fileTool
          joined="last"
          id={p.id + "-choose"}
          name="folder"
          label={p.title}
          onPress={p.choose}
        />
      </View>
    </Row>
  )
}

export function Mirror(p: {
  id?: string
  value: string
  items: string[]
  change: (value: string) => void
}) {
  const open = signal(false)
  const options = computed(() => {
    const query = p.value.toLowerCase()
    return p.items
      .filter((value) => value.toLowerCase().includes(query) || query.includes(value.toLowerCase()))
      .map((value) => ({ value, title: value.toLowerCase().includes(query) ? value : p.value }))
  })
  const set = (value: string) => {
    p.change(value)
    open.set(false)
  }
  return (
    <Combobox
      testID={p.id ?? "compose-mirror"}
      inputTestID={(p.id ?? "compose-mirror") + "-input"}
      accessibilityLabel={label("podman.DockerImageMirror")}
      class={combo}
      inputClass={inputClass}
      multiple
      query={p.value}
      items={options()}
      value={p.value ? [p.value] : []}
      open={open() && !!options().length}
      onOpenChange={(e) => open.set(e.open)}
      onQueryChange={(e) => {
        p.change(e.query)
        open.set(true)
      }}
      onChange={(e) => set(e.value.at(-1) ?? p.value)}
      offset={36}
      popupClass={popup}
      listClass="max-h-[260px]"
      itemClass={itemClass}
      renderItem={(item) => <Text class="text-sm text-dialog-foreground">{item.value}</Text>}
      suffix={
        <If when={!!p.value}>
          <IconButton name="close" size={12} label={t("clear")} onPress={() => set("")} />
        </If>
      }
    />
  )
}

export function BaseFields(p: {
  base: Base
  update: (patch: Partial<Base>) => void
  mirrors: string[]
  choose: () => void
}) {
  return (
    <View class="pt-2">
      <Row title={label("common.label.name")} required>
        <Input
          testID="compose-name"
          class={field + "h-8"}
          accessibilityLabel={label("common.label.name")}
          value={p.base.name}
          onChange={(e) => p.update({ name: e.value })}
        />
      </Row>
      <Path
        id="compose-dir"
        title={label("podman.ComposeFileSaveDir")}
        required
        value={p.base.dir}
        change={(dir) => p.update({ dir })}
        choose={p.choose}
      />
      <Row title={label("host.projectName")}>
        <Input
          testID="compose-flag"
          class={field + "h-8"}
          accessibilityLabel={label("host.projectName")}
          placeholder="docker-compose -p xxxx"
          value={p.base.flag}
          onChange={(e) => p.update({ flag: e.value })}
        />
      </Row>
      <Row title={label("common.label.comment")}>
        <Input
          testID="compose-comment"
          multiline
          class={field + "h-[94px] py-1"}
          accessibilityLabel={label("common.label.comment")}
          value={p.base.comment}
          onChange={(e) => p.update({ comment: e.value })}
        />
      </Row>
      <Row title={label("podman.DockerImageMirror")}>
        <Mirror value={p.base.mirror} items={p.mirrors} change={(mirror) => p.update({ mirror })} />
      </Row>
    </View>
  )
}

function DocRoot(p: {
  id: string
  api: BuilderApi
  root: string
  value: string
  change: (docRoot: string) => void
}) {
  const children = signal<string[]>([])
  let last = "",
    sequence = 0,
    timer: ReturnType<typeof setTimeout> | undefined
  effect(() => {
    const root = p.root
    if (last === root) return
    last = root
    const current = ++sequence
    clearTimeout(timer)
    children.set([])
    if (root)
      timer = setTimeout(async () => {
        try {
          const dirs = await p.api.subdirs(root)
          if (current === sequence) children.set(dirs)
        } catch {
          if (current === sequence) children.set([])
        }
      }, 180)
  })
  cleanup(() => {
    sequence++
    clearTimeout(timer)
  })
  return (
    <Row title={label("host.runDirectory")}>
      <ChoiceField
        fill
        dropdown
        id={p.id}
        label={label("host.runDirectory")}
        value={p.value}
        items={["/", ...children()].map((value) => ({ value, title: value }))}
        onChange={p.change}
      />
    </Row>
  )
}

function Port(p: { id: string; port: string; local: string; change: (value: string) => void }) {
  return (
    <View class="flex-row items-center justify-between">
      <View class="flex-1 min-w-0 flex-row items-center rounded border border-input bg-dropdown-focus h-8 px-2 gap-1">
        <Text class="text-sm text-disabled">{label("podman.ContainerPort")}</Text>
        <Text class="text-sm text-disabled">{p.port}</Text>
      </View>
      <Text class="mx-3 text-sm text-dialog-foreground">→</Text>
      <View class="flex-1 min-w-0 flex-row items-center rounded border border-input focus-within:border-primary bg-card h-8 px-2 gap-1">
        <Text class="text-sm text-disabled">{label("podman.LocalPort")}</Text>
        <Input
          testID={p.id}
          accessibilityLabel={label("podman.LocalPort") + " " + p.port}
          class={inputClass}
          value={p.local}
          placeholder={label("podman.LocalPort")}
          onChange={(e) => p.change(e.value)}
        />
      </View>
    </View>
  )
}

function envLabel(key: string) {
  return key.startsWith("MYSQL_") ? label("podman." + key) : t("podmanBuilder." + key)
}

export function ServiceFields(p: {
  name: ModuleName
  api: BuilderApi
  form: Form
  update: (patch: Partial<Form>) => void
  choose: () => void
  preview: () => void
  busy: boolean
}) {
  const recipe = recipes[p.name]
  const prefix = "compose-" + recipe.service + "-"
  const options = computed(() =>
    [...new Set(["latest", ...(p.api.tags()[recipe.image] ?? [])])].map((value) => ({
      value,
      title: value,
    })),
  )
  const root = (wwwRoot: string) => p.update({ wwwRoot, docRoot: "/" })
  return (
    <View class="pb-[7px]">
      <Row title={label("base.version")}>
        <Combobox
          testID={prefix + "version"}
          inputTestID={prefix + "version-input"}
          accessibilityLabel={label("base.version")}
          class={combo}
          inputClass={inputClass}
          items={options()}
          value={[p.form.version]}
          placeholder={p.form.version}
          onChange={(e) => {
            if (e.value[0]) p.update({ version: e.value[0] })
          }}
          triggerButton={
            <View
              class="size-3.5 items-center justify-center"
              accessibilityLabel={label("base.version")}
            >
              <View class="size-2 rotate-45 mb-1 border-b border-r border-disabled" />
            </View>
          }
          offset={12}
          popupClass={popup}
          listClass="max-h-[260px]"
          itemClass={itemClass}
          renderItem={(item) => (
            <Text
              class={
                item.value === p.form.version
                  ? "text-sm font-semibold text-primary"
                  : "text-sm text-dialog-foreground"
              }
            >
              {item.title}
            </Text>
          )}
        />
      </Row>
      <Row title={label("podman.PortBind")}>
        <View class="gap-3">
          <Each of={recipe.ports} key={(port) => port}>
            {(port, index) => (
              <Port
                id={prefix + port()}
                port={port()}
                local={p.form.localPorts[index()]}
                change={(value) =>
                  p.update({ localPorts: p.form.localPorts.map((v, i) => (index() === i ? value : v)) })
                }
              />
            )}
          </Each>
        </View>
      </Row>
      <If when={!!recipe.root}>
        <Path
          id={prefix + "root"}
          title={label("host.placeholderRootPath")}
          value={p.form.wwwRoot}
          change={root}
          choose={p.choose}
        />
      </If>
      <If when={!!recipe.docRoot}>
        <DocRoot
          id={prefix + "doc-root"}
          api={p.api}
          root={p.form.wwwRoot}
          value={p.form.docRoot}
          change={(docRoot) => p.update({ docRoot })}
        />
      </If>
      <If when={recipe.command !== undefined}>
        <Row title={label("common.label.startCommand")}>
          <Input
            testID={prefix + "command"}
            class={field + "h-8"}
            accessibilityLabel={label("common.label.startCommand")}
            value={p.form.command}
            onChange={(e) => p.update({ command: e.value })}
          />
        </Row>
      </If>
      <If when={recipe.persistence !== undefined}>
        <Row title={label("podman.Persistence")}>
          <View class="flex-row items-center h-8">
            <Toggle
              preference
              id={prefix + "persistence"}
              label={label("podman.Persistence")}
              checked={p.form.persistence}
              onChange={() => p.update({ persistence: !p.form.persistence })}
            />
          </View>
        </Row>
      </If>
      <Each of={recipe.fields ?? []} key={(key) => key}>
        {(key) => (
          <Row title={envLabel(key())}>
            <Input
              testID={prefix + key()}
              class={field + "h-8"}
              accessibilityLabel={envLabel(key())}
              placeholder={key()}
              value={String(p.form.environment[key()])}
              onChange={(e) => p.update({ environment: { ...p.form.environment, [key()]: e.value } })}
            />
          </Row>
        )}
      </Each>
      <View class="flex-row mb-[18px]">
        <Action
          primary
          id={prefix + "preview"}
          label={"Docker Compose " + label("common.action.preview")}
          onPress={p.preview}
          disabled={p.busy}
        />
      </View>
    </View>
  )
}
