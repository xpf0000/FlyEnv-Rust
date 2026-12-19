import { Scroll, signal, Text, View } from "nsh"
import { Button, Dialog, Input, Select, Switch } from "nsh/base"
import codeIcon from "../../../assets/icons/tools/code-library.svg"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Action, confirm, outline, row } from "../../components/UI"
import { fail } from "../../core/Notification"
import type { CodeLibrary, CodeLibraryGroup, CodeLibraryItem, Operations } from "./Wire"
import { toolText as tr } from "./lang"

const languages = (library: CodeLibrary) => library.langs.filter(item => item.show).map(item => ({ value: item.type, title: item.type }))
const newId = () => crypto.randomUUID().replaceAll("-", "_")

export function createCodeLibraryTool(client: ModuleClient<Installation, Operations>) {
  const library = signal<CodeLibrary | null>(null)
  const busy = signal(false)
  const groupEditor = signal<CodeLibraryGroup | null>(null)
  const itemEditor = signal<CodeLibraryItem | null>(null)
  const groupName = signal("")
  const itemName = signal("")
  const itemComment = signal("")
  const itemValue = signal("")
  const settingsOpen = signal(false)

  const load = async () => {
    if (busy()) return
    busy.set(true)
    try { library.set(await client.specific("codeLibrary", {})) } catch (error) { fail(error) } finally { busy.set(false) }
  }
  const commit = async (next: CodeLibrary) => {
    busy.set(true)
    try { library.set(await client.specific("setCodeLibrary", next)) } catch (error) { fail(error) } finally { busy.set(false) }
  }
  const currentLanguage = () => library()?.langType ?? ""
  const groups = () => library()?.group.filter(item => item.type === currentLanguage()) ?? []
  const ungrouped = () => library()?.items.filter(item => item.fromType === currentLanguage() && !item.groupID) ?? []
  const selectedItem = () => library()?.items.find(item => item.id === library()?.itemID)
  const selectLanguage = (value: string) => {
    const current = library(); if (!current) return
    const firstItem = current.items.find(item => item.fromType === value && !item.groupID)
    const firstGroup = current.group.find(item => item.type === value)
    void commit({ ...current, langType: value, groupID: firstItem ? "" : firstGroup?.id ?? "", itemID: firstItem?.id ?? "" })
  }
  const selectGroup = (id: string) => { const current = library(); if (current) void commit({ ...current, groupID: id, itemID: "" }) }
  const selectItem = (id: string) => { const current = library(); if (current) void commit({ ...current, itemID: id, groupID: "" }) }
  const toggleLanguage = (type: string) => { const current = library(); if (current) void commit({ ...current, langs: current.langs.map(item => item.type === type ? { ...item, show: !item.show } : item) }) }
  const moveGroupToTop = (group: CodeLibraryGroup) => { const current = library(); if (current) void commit({ ...current, group: [group, ...current.group.filter(item => item.id !== group.id)] }) }
  const moveItemToTop = (item: CodeLibraryItem) => { const current = library(); if (current) void commit({ ...current, items: [item, ...current.items.filter(entry => entry.id !== item.id)] }) }
  const editGroup = (group?: CodeLibraryGroup) => { groupEditor.set(group ?? { id: newId(), type: currentLanguage(), name: "" }); groupName.set(group?.name ?? "") }
  const saveGroup = () => {
    const current = library(); const editor = groupEditor(); const name = groupName().trim()
    if (!current || !editor || !name) return
    const exists = current.group.some(item => item.id === editor.id)
    const nextGroups = exists ? current.group.map(item => item.id === editor.id ? { ...item, name } : item) : [{ ...editor, name }, ...current.group]
    groupEditor.set(null)
    void commit({ ...current, group: nextGroups, groupID: exists ? current.groupID : editor.id, itemID: "" })
  }
  const deleteGroup = async (group: CodeLibraryGroup) => {
    const current = library(); if (!current || !(await confirm(tr("GroupDelTips"), group.name))) return
    const nextGroups = current.group.filter(item => item.id !== group.id)
    const nextItems = current.items.filter(item => item.groupID !== group.id)
    void commit({ ...current, group: nextGroups, items: nextItems, groupID: current.groupID === group.id ? (nextGroups.find(item => item.type === currentLanguage())?.id ?? "") : current.groupID, itemID: "" })
  }
  const editItem = (item?: CodeLibraryItem) => {
    itemEditor.set(item ?? { id: newId(), groupID: "", value: "", fromType: currentLanguage(), toValue: "", comment: "", name: "" });
    itemName.set(item?.name ?? ""); itemComment.set(item?.comment ?? ""); itemValue.set(item?.value ?? "")
  }
  const saveItem = () => {
    const current = library(); const editor = itemEditor(); const name = itemName().trim()
    if (!current || !editor || !name) return
    const item = { ...editor, name, comment: itemComment(), value: itemValue(), fromType: currentLanguage() }
    const exists = current.items.some(entry => entry.id === editor.id)
    const nextItems = exists ? current.items.map(entry => entry.id === editor.id ? item : entry) : [item, ...current.items]
    itemEditor.set(null)
    void commit({ ...current, items: nextItems, itemID: item.id, groupID: "" })
  }
  const deleteItem = async (item: CodeLibraryItem) => {
    const current = library(); if (!current || !(await confirm(tr("delete"), item.name))) return
    void commit({ ...current, items: current.items.filter(entry => entry.id !== item.id), itemID: current.itemID === item.id ? "" : current.itemID })
  }

  function SettingsDialog() {
    return <If when={settingsOpen()}><Dialog role="dialog" testID="tools-code-library-settings" onOpenChange={({ open }) => { if (!open) settingsOpen.set(false) }} class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg" style={{ width: 420, marginTop: 120 }}><View class="gap-2"><Text class="text-lg text-foreground">{tr("CodeLanguage")}</Text><Each of={library()?.langs ?? []} key={lang => lang.type}>{lang => <View class="h-8 flex-row items-center justify-between"><Text class="text-sm text-foreground">{lang().type}</Text><Switch testID={"tools-code-library-language-" + lang().type} accessibilityLabel={lang().type} checked={lang().show} onChange={() => toggleLanguage(lang().type)} trackClass="h-5 w-10 rounded-full bg-form-switch-off checked:bg-primary" thumbClass="size-4 rounded-full bg-knob checked:translate-x-5" /></View>}</Each><View class="flex-row justify-end"><Action label={tr("calendarConfirm")} onPress={() => settingsOpen.set(false)} /></View></View></Dialog></If>
  }

  function EditorDialog() {
    return <If when={!!groupEditor()}><Dialog role="dialog" testID="tools-code-library-group-dialog" onOpenChange={({ open }) => { if (!open) groupEditor.set(null) }} class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg" style={{ width: 420, marginTop: 120 }}><View class="gap-3"><Text class="text-lg text-foreground">{tr("GroupName")}</Text><Input testID="tools-code-library-group-name" value={groupName()} placeholder={tr("GroupNameInput")} onChange={({ value }) => groupName.set(value)} class="h-8 rounded border border-input bg-background px-2 text-sm text-foreground" /><View class="flex-row justify-end gap-2"><Action label={tr("calendarCancel")} onPress={() => groupEditor.set(null)} /><Action id="tools-code-library-group-save" label={tr("calendarConfirm")} primary onPress={saveGroup} /></View></View></Dialog></If>
  }
  function ItemDialog() {
    return <If when={!!itemEditor()}><Dialog role="dialog" testID="tools-code-library-item-dialog" onOpenChange={({ open }) => { if (!open) itemEditor.set(null) }} class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg" style={{ width: 600, marginTop: 80 }}><View class="gap-3"><Text class="text-lg text-foreground">{tr("CodeLibrary")}</Text><Input testID="tools-code-library-item-name" value={itemName()} placeholder={tr("NameNeed")} onChange={({ value }) => itemName.set(value)} class="h-8 rounded border border-input bg-background px-2 text-sm text-foreground" /><Input testID="tools-code-library-item-comment" value={itemComment()} placeholder={tr("comment")} onChange={({ value }) => itemComment.set(value)} class="h-8 rounded border border-input bg-background px-2 text-sm text-foreground" /><Input testID="tools-code-library-item-value" multiline value={itemValue()} placeholder={tr("CodeLibrary")} onChange={({ value }) => itemValue.set(value)} class="min-h-28 rounded border border-input bg-background p-2 text-sm text-foreground" /><View class="flex-row justify-end gap-2"><Action label={tr("calendarCancel")} onPress={() => itemEditor.set(null)} /><Action id="tools-code-library-item-save" label={tr("calendarConfirm")} primary onPress={saveItem} /></View></View></Dialog></If>
  }
  function Page() {
    if (!library()) void load()
    const item = selectedItem()
    return <View testID="tools-code-library-page" class="min-w-0 flex-1 gap-3"><View class={row + " flex-wrap"}><Select testID="tools-code-library-language" accessibilityLabel={tr("CodeLanguage")} value={currentLanguage()} items={library() ? languages(library()!) : []} onChange={({ value }) => { if (value) selectLanguage(value) }} trigger={<View class="h-8 min-w-32 flex-row items-center rounded border border-input bg-background px-2"><Text class="text-sm text-foreground">{currentLanguage()}</Text></View>} /><Action id="tools-code-library-settings-open" label={tr("settings")} onPress={() => settingsOpen.set(true)} /><Action id="tools-code-library-add-group" label={tr("Group")} onPress={() => editGroup()} /><Action id="tools-code-library-add-item" label={tr("CodeResult")} onPress={() => editItem()} /></View><View class="min-h-0 flex-1 flex-row gap-3"><Scroll class={outline + " w-56 shrink-0 p-2"}><View class="gap-1"><Text class="px-2 py-1 text-xs text-muted-foreground">{tr("Group")}</Text><Each of={groups()} key={group => group.id}>{group => <View class="gap-1"><View class="flex-row items-center gap-1"><Button testID={"tools-code-library-group-" + group().id} selected={library()?.groupID === group().id} onPress={() => selectGroup(group().id)} class="min-h-8 min-w-0 flex-1 rounded px-2 text-left selected:bg-accent"><Text class="text-sm text-foreground" style={{ numberOfLines: 1 }}>{group().name}</Text></Button><Button accessibilityLabel={tr("editTool")} onPress={() => editGroup(group())} class="size-7"><Text class="text-sm text-foreground">✎</Text></Button><Button accessibilityLabel={tr("delete")} onPress={() => void deleteGroup(group())} class="size-7"><Text class="text-sm text-foreground">×</Text></Button></View><If when={library()?.groupID === group().id}><Each of={library()?.items.filter(item => item.groupID === group().id) ?? []} key={entry => entry.id}>{entry => <View class="ml-3 flex-row items-center"><Button testID={"tools-code-library-item-" + entry().id} selected={library()?.itemID === entry().id} onPress={() => selectItem(entry().id)} class="min-h-7 min-w-0 flex-1 rounded px-2 text-left selected:bg-accent"><Text class="text-sm text-foreground">{entry().name}</Text></Button><Button accessibilityLabel={tr("editTool")} onPress={() => editItem(entry())} class="size-7"><Text class="text-xs text-foreground">✎</Text></Button><Button accessibilityLabel={tr("delete")} onPress={() => void deleteItem(entry())} class="size-7"><Text class="text-xs text-foreground">×</Text></Button><Button accessibilityLabel={tr("moveToTop")} onPress={() => moveItemToTop(entry())} class="size-7"><Text class="text-xs text-foreground">↑</Text></Button></View>}</Each></If><Button accessibilityLabel={tr("moveToTop")} onPress={() => moveGroupToTop(group())} class="h-6 px-2"><Text class="text-xs text-muted-foreground">↑ {tr("moveToTop")}</Text></Button></View>}</Each><Each of={ungrouped()} key={entry => entry.id}>{entry => <View class="flex-row items-center"><Button testID={"tools-code-library-item-" + entry().id} selected={library()?.itemID === entry().id} onPress={() => selectItem(entry().id)} class="min-h-8 min-w-0 flex-1 rounded px-2 text-left selected:bg-accent"><Text class="text-sm text-foreground">{entry().name}</Text></Button><Button accessibilityLabel={tr("editTool")} onPress={() => editItem(entry())} class="size-7"><Text class="text-xs text-foreground">✎</Text></Button><Button accessibilityLabel={tr("delete")} onPress={() => void deleteItem(entry())} class="size-7"><Text class="text-xs text-foreground">×</Text></Button><Button accessibilityLabel={tr("moveToTop")} onPress={() => moveItemToTop(entry())} class="size-7"><Text class="text-xs text-foreground">↑</Text></Button></View>}</Each></View></Scroll><Scroll class={outline + " min-w-0 flex-1 p-4"}>{item ? <View class="gap-3"><View class="flex-row items-center justify-between"><Text class="text-lg font-semibold text-foreground">{item.name}</Text><View class="flex-row gap-2"><Action label={tr("editTool")} onPress={() => editItem(item)} /><Action label={tr("delete")} onPress={() => void deleteItem(item)} /></View></View><Text class="text-sm text-muted-foreground">{item.comment}</Text><Text class="rounded border border-input bg-background p-3 text-sm text-foreground">{item.value || " "}</Text></View> : <Text class="text-sm text-muted-foreground">{tr("noTools")}</Text>}</Scroll></View><SettingsDialog /><EditorDialog /><ItemDialog /></View>
  }
  return { id: "CodeLibrary", icon: codeIcon, category: "code", label: () => tr("CodeLibrary"), page: () => <Page /> }
}
