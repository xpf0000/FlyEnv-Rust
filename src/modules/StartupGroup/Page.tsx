import { cleanup, Scroll, signal, Text, View, windowSize } from "nsh"
import {
  Action,
  Check,
  confirm,
  Empty,
  faint,
  font,
  IconButton,
  outline,
  panel,
  row,
  Toggle,
} from "../../components/UI/index"
import { fail } from "../../core/Notification"
import { hasActiveLicense } from "../../store/License"
import { t } from "../../lang/index"
import { Editor } from "./Editor"
import { groupText as tr } from "./lang"
import { memberName, memberPath } from "./Members"
import type { GroupModel, MemberState } from "./Model"
import { moved, OrderHandle, OrderPositions } from "./Order"
import type { Group } from "./Wire"

function groupState(states: MemberState[]) {
  if (states.includes("invalid")) return "invalid"
  if (states.includes("executing")) return "executing"
  if (!states.includes("running")) return "stopped"
  return states.every((s) => s === "running") ? "running" : "partial-running"
}

function GroupCard(p: {
  group: Group
  model: GroupModel
  edit: () => void
  order: ReturnType<typeof OrderHandle>
}) {
  const m = p.model
  const states = () => p.group.items.map((item) => m.state(item))
  const running = () => states().includes("running")
  const blocked = () => m.loading() || m.busy() || states().includes("executing")
  const remove = async () => {
    const group = p.group
    if (blocked() || !(await confirm(t("remove"), tr("deleteConfirm", { name: group.name })))) return
    if (m.groups().some((g) => g.id === group.id && g.updatedAt === group.updatedAt) && !blocked())
      await m.remove(group.id)
  }
  return (
    <View class={outline + " overflow-hidden"}>
      <View class={row + " border-b border-border px-4 py-3"}>
        {p.order}
        <View class="min-w-0 flex-1 gap-1">
          <View class={row}>
            <View class="size-3 rounded-full" style={{ backgroundColor: p.group.color || "#409eff" }} />
            <Text class="min-w-0 flex-1 text-base font-semibold text-foreground" style={{ numberOfLines: 1 }}>
              {p.group.name}
            </Text>
          </View>
          <If when={!!p.group.description}>
            <Text class={faint} style={{ numberOfLines: 2 }}>
              {p.group.description}
            </Text>
          </If>
        </View>
        <Text class={faint}>{tr("state-" + groupState(states()))}</Text>
        <Toggle
          id={"group-run-" + p.group.id}
          label={p.group.name + " · " + t(running() ? "stop" : "start")}
          checked={running()}
          disabled={blocked() || !p.group.items.length}
          onChange={() => void m.run(p.group.id, running() ? "stop" : "start")}
        />
      </View>
      <Scroll class="h-[248px] px-4 py-3">
        <If when={!p.group.items.length}>
          <Empty label={tr("emptyMembers")} />
        </If>
        <View class="gap-2">
          <Each of={p.group.items} key={(i) => i.id}>
            {(item) => {
              const label = () => memberName(m, item())
              const state = () => m.state(item())
              const result = () => m.results().find((r) => r.groupId === p.group.id && r.id === item().id)
              return (
                <View class={row + " " + outline + " px-3 py-2"}>
                  <View class="min-w-0 flex-1 gap-1">
                    <Text class={font + " font-medium"} style={{ numberOfLines: 1 }}>
                      {label()}
                    </Text>
                    <Text class={faint} style={{ numberOfLines: 1 }}>
                      {memberPath(item())}
                    </Text>
                    <If when={!!result()}>
                      <Text
                        class={result()?.error ? "text-xs text-destructive" : faint}
                        accessibilityLiveRegion="polite"
                      >
                        {tr("outcome-" + result()!.outcome) +
                          (result()!.error ? " · " + result()!.error : "")}
                      </Text>
                    </If>
                  </View>
                  <If when={state() === "invalid"}>
                    <Text class="text-xs text-destructive">{tr("state-invalid")}</Text>
                  </If>
                  <Toggle
                    id={"member-run-" + item().id}
                    checked={state() === "running"}
                    label={label() + " · " + t(state() === "running" ? "stop" : "start")}
                    disabled={blocked() || state() === "invalid"}
                    onChange={() =>
                      void m.run(p.group.id, state() === "running" ? "stop" : "start", item().id)
                    }
                  />
                </View>
              )
            }}
          </Each>
        </View>
      </Scroll>
      <View class={row + " justify-between border-t border-border px-4 py-2"}>
        <Check
          label={tr("default")}
          checked={p.group.id === m.defaultId()}
          disabled={blocked() || !p.group.items.length}
          onChange={(v) => void m.setDefault(v ? p.group.id : undefined)}
        />
        <View class={row}>
          <IconButton
            id={"group-edit-" + p.group.id}
            name="edit"
            label={tr("edit")}
            disabled={blocked()}
            onPress={p.edit}
          />
          <IconButton
            id={"group-remove-" + p.group.id}
            name="delete"
            label={t("remove")}
            disabled={blocked()}
            onPress={() => void remove()}
          />
        </View>
      </View>
    </View>
  )
}

export default function Page(p: { model: GroupModel }) {
  const m = p.model
  const editing = signal<{ group?: Group } | null>(null),
    width = signal(0),
    warning = signal("")
  const frames = new OrderPositions()
  const refresh = () => m.load()
  const checking = signal(false)
  let open = true
  cleanup(() => { open = false })
  const add = async () => {
    if (m.busy() || m.loading() || checking() || !m.hasSnapshot()) return
    warning.set("")
    if (m.groups().length) {
      checking.set(true)
      try {
        if (!await hasActiveLicense()) {
          if (open) warning.set(tr("licenseTips"))
          return
        }
      } catch (error) {
        if (open) fail(error)
        return
      } finally {
        if (open) checking.set(false)
      }
    }
    if (open) editing.set({})
  }
  const changeOrder = (from: number, to: number) => {
    if (m.busy() || to < 0 || from === to) return
    void m.reorder(
      moved(
        m.groups().map((g) => g.id),
        from,
        to,
      ),
    )
  }
  const columns = () => (windowSize().width >= 1536 ? 3 : windowSize().width >= 1280 ? 2 : 1)
  return (
    <View class={panel} onLayout={(e) => width.set(e.bounds.size.width)}>
      <View class={row + " justify-between border-b border-border px-4 py-3"}>
        <Text class="min-w-0 flex-1 text-xl font-semibold text-foreground">{tr("title")}</Text>
        <IconButton
          name="Refresh"
          label={t("refresh")}
          id="group-reload"
          loading={m.loading()}
          disabled={m.loading() || m.busy()}
          onPress={() => void refresh()}
        />
        <Action primary label={tr("add")} id="group-add" disabled={m.loading() || m.busy() || checking() || !m.hasSnapshot()} onPress={() => void add()} />
      </View>
      <If when={!!warning() || !!m.error()}>
        <View class="px-4 pt-2">
          <Text accessibilityLiveRegion="assertive" class="text-sm text-destructive">
            {warning() || m.error()}
          </Text>
        </View>
      </If>
      <Scroll class="min-h-0 flex-1">
        <If when={!m.groups().length && (m.loading() || m.hasSnapshot())}>
          <Empty label={m.loading() ? t("loading") : tr("noGroups")} />
        </If>
        <View class="flex-row flex-wrap gap-3 p-3">
          <Each of={m.groups()} key={(g) => g.id}>
            {(g, i) => (
              <View
                onLayout={(e) => frames.frames.set(g().id, e.bounds)}
                style={{ width: Math.max(1, Math.floor((width() - 26 - 12 * (columns() - 1)) / columns())) }}
              >
                <GroupCard
                  group={g()}
                  model={m}
                  edit={() => {
                    warning.set("")
                    editing.set({ group: g() })
                  }}
                  order={
                    <If when={m.groups().length > 1}>
                      <OrderHandle
                        id={"group-order-" + g().id}
                        label={g().name}
                        index={i()}
                        count={m.groups().length}
                        disabled={m.busy()}
                        move={(to) => changeOrder(i(), to)}
                        drop={(e) =>
                          changeOrder(
                            i(),
                            frames.destination(
                              m.groups().map((v) => v.id),
                              i(),
                              e,
                            ),
                          )
                        }
                      />
                    </If>
                  }
                />
              </View>
            )}
          </Each>
        </View>
      </Scroll>
      <If when={!!editing()}>
        <Editor group={editing()?.group} model={m} close={() => editing.set(null)} />
      </If>
    </View>
  )
}
