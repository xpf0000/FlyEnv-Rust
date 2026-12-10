import { cleanup, Image, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, ColorField, ColorPicker, ColorSlider, ColorSwatch, Dialog, Input } from "nsh/base"
import {
  Action,
  Check,
  confirm,
  Empty,
  faint,
  font,
  IconButton,
  outline,
  row,
} from "../../components/UI/index"
import { t } from "../../lang/index"
import disclosure from "./disclosure.svg"
import { groupText as tr } from "./lang"
import { candidateFor, memberKey, memberName, sections, toggleItem } from "./Members"
import type { Candidate, GroupModel } from "./Model"
import { moved, OrderHandle, OrderPositions } from "./Order"
import type { Draft, Group, Member } from "./Wire"

export function Editor(p: { model: GroupModel; group?: Group; close: () => void }) {
  const model = p.model
  const initial = p.group
  const draft = signal<Draft>({
    name: initial?.name || "",
    description: initial?.description || "",
    color: initial?.color || "#409eff",
    continueOnFailure: initial?.continueOnFailure || false,
    items: [...(initial?.items || [])],
  })
  const step = signal(0),
    loading = signal(true),
    unavailable = signal(false),
    removedInvalid = signal(false)
  const openModules = signal<string[]>([]),
    closedSections = signal<string[]>([]),
    validation = signal("")
  const frames = new OrderPositions()
  let active = true
  cleanup(() => {
    active = false
    model.dirty.set(false)
  })
  const update = (patch: Partial<Draft>) => {
    if (model.busy()) return
    model.dirty.set(true)
    draft.update((item) => ({ ...item, ...patch }))
    validation.set("")
  }
  const refresh = async () => {
    loading.set(true)
    unavailable.set(false)
    const ok = await model.loadCandidates()
    if (!active) return
    loading.set(false)
    if (!ok) {
      unavailable.set(true)
      return
    }
    const items = draft().items.filter((item) => candidateFor(model.candidates(), item))
    if (items.length !== draft().items.length) {
      removedInvalid.set(true)
      draft.update((prev) => ({ ...prev, items }))
    }
    openModules.set([...new Set(items.map((item) => item.module))])
  }
  void refresh()
  const close = async () => {
    if (model.busy()) return
    if (model.dirty() && !(await confirm(tr("edit"), tr("discard")))) return
    if (active && !model.busy()) p.close()
  }
  const next = () => {
    if (!draft().name.trim()) {
      validation.set(tr("nameRequired"))
      return
    }
    step.set(Math.min(2, step() + 1))
  }
  const save = async () => {
    if (model.busy() || unavailable() || loading()) return
    const d = draft()
    const ok = await model.save(
      {
        ...d,
        name: d.name.trim(),
        description: d.description?.trim() || undefined,
        continueOnFailure: d.continueOnFailure || undefined,
      },
      initial?.id,
    )
    if (ok && active) p.close()
  }
  const selected = (c: Candidate) => draft().items.some((item) => memberKey(item) === memberKey(c.item))
  const conflict = (c: Candidate) =>
    selected(c) &&
    c.port &&
    draft().items.some(
      (item) =>
        memberKey(item) !== memberKey(c.item) && candidateFor(model.candidates(), item)?.port === c.port,
    )
  const move = (from: number, to: number) => {
    if (to >= 0 && to !== from) update({ items: moved(draft().items, from, to) })
  }
  const remove = (item: Member) =>
    update({ items: draft().items.filter((old) => memberKey(old) !== memberKey(item)) })
  const steps = ["basicInfo", "selectServices", "startOrder"]
  const title = () => tr(initial ? "edit" : "add")
  return (
    <Dialog
      open
      accessibilityLabel={title()}
      backdropClass="bg-overlay"
      onOpenChange={(e) => {
        if (!e.open) void close()
      }}
      class="m-auto rounded-lg border border-border bg-card p-5"
      style={{
        width: Math.min(760, windowSize().width - 32),
        height: Math.round(windowSize().height * 0.75),
      }}
    >
      <View class="min-h-0 flex-1 gap-4">
        <Text class="text-lg font-semibold text-foreground">{title()}</Text>
        <View class="flex-row items-center gap-2">
          <Each of={steps} key={(s) => s}>
            {(s, index) => (
              <View class="flex-1 gap-1">
                <Text class={index() === step() ? "text-sm font-semibold text-primary" : faint}>
                  {tr(s())}
                </Text>
                <View class={index() <= step() ? "h-0.5 bg-primary" : "h-0.5 bg-border"} />
              </View>
            )}
          </Each>
        </View>
        <Scroll class="min-h-0 flex-1" testID="group-editor-body">
          <If when={step() === 0}>
            <View class="gap-3">
              <View class="gap-1">
                <Text class={font}>{tr("name")}</Text>
                <Input
                  testID="group-name"
                  disabled={model.busy()}
                  accessibilityLabel={tr("name")}
                  value={draft().name}
                  maxLength={64}
                  onChange={(e) => update({ name: e.value })}
                  class="h-9 rounded-md border border-input px-3 text-foreground focus:border-primary"
                />
              </View>
              <View class="gap-1">
                <Text class={font}>{tr("description")}</Text>
                <Input
                  testID="group-description"
                  disabled={model.busy()}
                  accessibilityLabel={tr("description")}
                  multiline
                  maxLength={240}
                  value={draft().description || ""}
                  onChange={(e) => update({ description: e.value })}
                  class="h-20 rounded-md border border-input px-3 py-2 text-foreground focus:border-primary"
                />
              </View>
              <View class="gap-1">
                <Text class={font}>{tr("color")}</Text>
                <ColorPicker
                  disabled={model.busy()}
                  value={draft().color}
                  format="hex"
                  onChange={(e) => update({ color: e.formatted })}
                  class={row}
                >
                  <ColorSwatch class="size-7 rounded border border-border" />
                  <ColorField
                    format="hex"
                    accessibilityLabel={tr("color")}
                    class="h-8 w-24 rounded border border-input px-2 text-foreground"
                  />
                  <ColorSlider
                    channel="hue"
                    accessibilityLabel={tr("color")}
                    class="h-6 w-36 justify-center"
                    trackClass="h-2 rounded-full"
                    thumbClass="size-4 rounded-full border-2 border-input"
                  />
                </ColorPicker>
              </View>
              <Check
                label={tr("continueOnFailure")}
                disabled={model.busy()}
                checked={!!draft().continueOnFailure}
                onChange={(v) => update({ continueOnFailure: v })}
              />
            </View>
          </If>
          <If when={step() === 1}>
            <If when={loading() || unavailable() || !model.candidates().length}>
              <Empty
                label={loading() ? t("loading") : unavailable() ? model.error() : tr("noCandidates")}
                action={
                  unavailable() ? <Action label={t("retry")} onPress={() => void refresh()} /> : undefined
                }
              />
            </If>
            <If when={!loading() && !unavailable()}>
              <View class="gap-3">
                <Each of={sections(model)} key={(s) => s.id}>
                  {(section) => (
                    <View class="gap-1">
                      <Button
                        testID={"group-section-" + section().id}
                        accessibilityLabel={section().title}
                        expanded={!closedSections().includes(section().id)}
                        class="rounded px-2 py-2 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
                        onPress={() =>
                          closedSections.update((old) =>
                            old.includes(section().id)
                              ? old.filter((s) => s !== section().id)
                              : [...old, section().id],
                          )
                        }
                      >
                        <View class={row}>
                          <Image
                            src={disclosure}
                            class={
                              "size-3 tint-muted-foreground " +
                              (!closedSections().includes(section().id) ? "rotate-90" : "")
                            }
                          />
                          <Text class="text-sm font-semibold text-foreground">{section().title}</Text>
                        </View>
                      </Button>
                      <If when={!closedSections().includes(section().id)}>
                        <Each of={section().modules} key={(m) => m.id}>
                          {(mod) => (
                            <View class="ml-3 gap-1">
                              <Button
                                testID={"group-module-" + mod().id}
                                accessibilityLabel={mod().label}
                                expanded={openModules().includes(mod().id)}
                                class="border-b border-border px-2 py-2 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
                                onPress={() =>
                                  openModules.update((old) =>
                                    old.includes(mod().id)
                                      ? old.filter((m) => m !== mod().id)
                                      : [...old, mod().id],
                                  )
                                }
                              >
                                <View class={row}>
                                  <Image
                                    src={disclosure}
                                    class={
                                      "size-3 tint-muted-foreground " +
                                      (openModules().includes(mod().id) ? "rotate-90" : "")
                                    }
                                  />
                                  <Text class={font}>{mod().label}</Text>
                                </View>
                              </Button>
                              <If when={openModules().includes(mod().id)}>
                                <Each of={mod().items} key={(c) => memberKey(c.item)}>
                                  {(c) => (
                                    <Button
                                      testID={
                                        "group-candidate-" +
                                        mod().id +
                                        "-" +
                                        encodeURIComponent(
                                          c().item.versionBin || c().item.projectId || c().path,
                                        )
                                      }
                                      accessibilityLabel={c().label + " · " + c().path}
                                      selected={selected(c())}
                                      disabled={model.busy()}
                                      onPress={() => update({ items: toggleItem(draft().items, c()) })}
                                      class={
                                        (selected(c())
                                          ? "border-primary bg-accent"
                                          : "border-border bg-card") +
                                        " gap-1 rounded-md border px-3 py-2 hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
                                      }
                                    >
                                      <Text
                                        class={font + (selected(c()) ? " font-semibold text-primary" : "")}
                                      >
                                        {c().label}
                                      </Text>
                                      <Text class={faint} style={{ numberOfLines: 2 }}>
                                        {c().path}
                                      </Text>
                                      <If when={!!conflict(c())}>
                                        <Text class="text-xs text-warning">{tr("samePortWarning")}</Text>
                                      </If>
                                    </Button>
                                  )}
                                </Each>
                              </If>
                            </View>
                          )}
                        </Each>
                      </If>
                    </View>
                  )}
                </Each>
              </View>
            </If>
          </If>
          <If when={step() === 2}>
            <If when={!draft().items.length}>
              <Empty label={tr("emptyMembers")} />
            </If>
            <View class="gap-2">
              <Each of={draft().items} key={memberKey}>
                {(item, i) => (
                  <View
                    class={row + " " + outline + " px-3 py-2"}
                    onLayout={(e) => frames.frames.set(memberKey(item()), e.bounds)}
                  >
                    <Text class={faint}>{i() + 1}</Text>
                    <OrderHandle
                      id={"group-item-order-" + i()}
                      label={memberName(model, item())}
                      index={i()}
                      count={draft().items.length}
                      disabled={model.busy() || draft().items.length < 2}
                      move={(to) => move(i(), to)}
                      drop={(e) => move(i(), frames.destination(draft().items.map(memberKey), i(), e))}
                    />
                    <Text class={font + " min-w-0 flex-1"} style={{ numberOfLines: 2 }}>
                      {memberName(model, item())}
                    </Text>
                    <IconButton
                      name="delete"
                      id={"group-item-remove-" + i()}
                      disabled={model.busy()}
                      label={t("remove")}
                      onPress={() => remove(item())}
                    />
                  </View>
                )}
              </Each>
            </View>
          </If>
        </Scroll>
        <If when={removedInvalid()}>
          <Text class={faint}>{tr("invalidRemoved")}</Text>
        </If>
        <If when={!!validation() || !!model.error()}>
          <Text accessibilityLiveRegion="assertive" class="text-sm text-destructive">
            {validation() || model.error()}
          </Text>
        </If>
        <View class="flex-row items-center justify-between border-t border-border pt-3">
          <Action
            id="group-previous"
            label={tr("previous")}
            disabled={!step() || model.busy()}
            onPress={() => step.set(step() - 1)}
          />
          <View class={row}>
            <Action
              id="group-cancel"
              label={t("cancel")}
              disabled={model.busy()}
              onPress={() => void close()}
            />
            <If
              when={step() < 2}
              else={
                <Action
                  primary
                  id="group-save"
                  label={t("save")}
                  disabled={model.busy() || loading() || unavailable()}
                  onPress={() => void save()}
                />
              }
            >
              <Action
                primary
                id="group-next"
                label={tr("next")}
                disabled={model.busy() || (step() === 1 && (loading() || unavailable()))}
                onPress={next}
              />
            </If>
          </View>
        </View>
      </View>
    </Dialog>
  )
}
