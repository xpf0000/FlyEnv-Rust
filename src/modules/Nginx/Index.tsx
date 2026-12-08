import { signal } from "nsh"
import { Segments } from "../../ui"
import { t } from "../../i18n"
import Service from "../../NginxService"
import { Configuration, Logs } from "../../Files"
import Versions, { type TerminalAction } from "../../Versions"

const tab = signal("service")
const ngTabs = ["service", "versions", "config", "errorLog", "accessLog"]

export default function NginxPage(p: { onTerminal: (action: TerminalAction) => void }) {
  return (
    <>
      <Segments
        id="nginx-tabs"
        value={tab()}
        items={ngTabs.map((value) => ({ value, title: t(value) }))}
        onChange={(v) => tab.set(v)}
      />
      <If when={tab() === "service"}>
        <Service onVersions={() => tab.set("versions")} />
      </If>
      <If when={tab() === "versions"}>
        <Versions onTerminal={p.onTerminal} />
      </If>
      <If when={tab() === "config"}>
        <Configuration />
      </If>
      <If when={tab() === "errorLog"}>
        <Logs kind="error" />
      </If>
      <If when={tab() === "accessLog"}>
        <Logs kind="access" />
      </If>
    </>
  )
}
