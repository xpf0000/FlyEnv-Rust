// Isolated phpMyAdmin consumer. Both production owners run against a recording
// transport. No network, site file, Helper, database or browser is involved.
import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { notice, message } from "../../src/core/Notification"
import { locale } from "../../src/lang"
import { mysqlSite } from "../../src/modules/Hosts/MySQLSite"
import { adminSite } from "../../src/modules/MySQL/AdminSite"

function Probe() {
  const calls = signal<string[]>([])
  const root = "/tmp/private phpMyAdmin"
  let mode = "closed"
  let registered = false
  const transport = {
    async specific(name: string, args: {generation?:number;bin?:string;revision?:string;site?:{name:string;root:string}}) {
      calls.update(items => [...items, name])
      if (name === "sites") return {revision:"before", items:registered ? [{name:"phpmyadmin.test",root}] : []}
      if (name === "adminSiteInstall" || name === "adminSiteStatus") return {root}
      if (name === "siteCertificateAuthority") return null
      if (name === "saveSite") {
        if (args.revision !== "before" || args.site?.name !== "phpmyadmin.test" || args.site.root !== root || registered)
          throw Error("wrong site")
        registered = true
        return {applyError:mode === "web" ? "Web apply failed" : null}
      }
      if (name === "siteDnsStatus") {
        if (!registered) throw Error("not registered")
        if (mode === "unknown") throw Error("private path")
        const enabled = mode !== "closed"
        return {available:enabled, enabled, writeHosts:enabled, domains:["test"], running:enabled,
          installed:enabled ? ["test"] : [], conflicts:mode === "conflict" ? ["test"] : [],
          error:mode === "web" || mode === "hosts" ? "sensitive detail" : null}
      }
      if (name === "bindAdminSite" && args.bin === "/private/sql" && args.generation === 6) return true
      throw Error("unplanned " + name)
    },
  } as never
  const owner = mysqlSite(async () => [{bin:"/private/php", version:"8.4.23"}] as never, () => false, transport)
  const mysql = adminSite(owner, () => true, "mysql", transport)
  const maria = adminSite(owner, () => true, "mariadb", transport)
  const start = (name: string) => {
    const useMaria = name.startsWith("maria")
    locale.set(useMaria ? "zh-CN" : "en")
    mode = name.split("-")[1]
    registered = mode === "existing" || (mode === "again" && registered)
    calls.set([])
    notice.set(null)
    ;(useMaria ? maria : mysql).open({bin:"/private/sql",generation:6})
  }
  const ids = ["mysql-closed","mysql-unknown","mysql-conflict","mysql-existing","mysql-again",
    "maria-healthy","maria-hosts","maria-web","maria-existing","maria-again"]
  return <View class="p-5 gap-1">
    <Each of={ids}>{name => <Action label={name()} id={name()} onPress={() => start(name())} />}</Each>
    <Text>{"calls " + calls().join(",")}</Text>
    <Text>{notice() ? message(notice()!) : ""}</Text>
    {mysql.dialog()}
    {maria.dialog()}
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
