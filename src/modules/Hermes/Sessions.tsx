import { Image, Scroll, signal, untracked, View, Text } from "nsh"
import { Button } from "nsh/base"
import { confirm, font, panel } from "../../components/UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import Delete from "../../../assets/icons/element-plus/Delete.svg"
import { header, link, Refresh, Task } from "./Controls"
import { TableViewport, Cell, Loading, NoRows, rowStyle, Search } from "./Table"
import { label } from "./lang"
import type { HermesState } from "./State"
import type { Session } from "./Wire"

export function createSessions(state: HermesState) {
  const rows = signal<Session[]>([])
  const loading = signal(false)
  let pending: Promise<void> | undefined
  function refresh() {
    if (pending) return pending
    loading.set(true)
    return pending = state.client.specific("listSessions", {}).then(list => {
      if (state.current()) rows.set(list)
    }).catch(fail).finally(() => { loading.set(false); pending = undefined })
  }
  async function remove(row: Session) {
    if (await confirm(label("base.delAlertTitle"), label("base.delAlertContent")) && rows().includes(row))
      state.start("deleteSession", row.id, () => void refresh())
  }
  function Row(p: { entry?: Session }) {
    return <View class={rowStyle}>
      <Cell width="flex-1" head={!p.entry} text={p.entry?.name ?? label("hermes.sessionName")} />
      <Cell width="w-[140px]" head={!p.entry} text={p.entry?.lastActive ?? label("hermes.lastActive")} />
      <Cell width="w-[100px]" head={!p.entry} text={p.entry?.src ?? label("common.label.source")} />
      <Cell width="w-[220px]" head={!p.entry} text={p.entry?.id ?? label("hermes.id")} />
      <If when={!!p.entry} else={<Cell width="w-[100px]" center head text={label("base.operation")} />}>
        <View class="items-center w-[100px]">
          <Button testID={"hermes-delete-" + p.entry?.id} class={link + " size-6"}
            accessibilityLabel={t("delete")} onPress={() => void remove(p.entry!)}>
            <Image src={Delete} class="size-3.5 tint-destructive" />
          </Button>
        </View>
      </If>
    </View>
  }
  function page() {
    const query = signal("")
    const filtered = () => rows().filter(row => row.name.toLowerCase().includes(query().toLowerCase()))
    untracked(() => void refresh())
    return <View class={panel + " shadow-md"}>
      <View class={header}>
        <Text class={font}>{label("common.session.list")}</Text>
        <Refresh id="hermes-sessions-refresh" busy={loading()} refresh={() => void refresh()} />
      </View>
      <If when={state.task.active()} else={<View class="flex-1 min-h-0 p-5 gap-3">
        <Search id="hermes-session-search" placeholder={label("common.session.search")} value={query()} change={query.set} />
        <TableViewport min={640}>
          <Scroll class="flex-1 min-h-0">
            <Row />
            <Each of={filtered()} key={row => row.id}>{entry => <Row entry={entry()} />}</Each>
            <If when={!filtered().length}><NoRows illustration /></If>
          </Scroll>
        </TableViewport>
        <If when={loading()}><Loading /></If>
      </View>}><Task state={state} /></If>
    </View>
  }
  return { page, loading }
}
