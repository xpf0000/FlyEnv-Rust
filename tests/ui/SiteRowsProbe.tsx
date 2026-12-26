import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { SiteCells, SiteLinks, siteRows } from "../../src/modules/Hosts/SiteRows"
import type { Site } from "../../src/modules/Hosts/Wire"
import { Field } from "../../src/components/UI"

const site = (id: string, name: string, port: number, mark: string): Site => ({
  id, name, alias: "first.test\nsecond.test", root: "/srv/site", httpPort: port,
  httpsPort: 443, useSsl: true, cert: "/cert", key: "/key", phpBin: null, details: { mark },
})

function Probe() {
  const rows = [site("a", "a.b.test", 8080, "child"), site("b", "b.test", 80, "first"),
    site("c", "b.test", 9090, "second"), site("d", "nested.a.b.test", 8082, "nested")]
  const folded = signal(new Set<string>())
  const query = signal("")
  const visible = () => siteRows(rows, query(), folded())
  return <View class="flex-1 gap-3">
    <Field id="filter" placeholder="" value={query()} onChange={query.set} />
    <Text>{visible().map(row => row.site.id + row.depth).join(",")}</Text>
    <Each of={visible()} key={row => row.site.id}>{row => <View class="flex-row">
      <SiteCells row={row()} snapshot={{ items: rows, total: rows.length + 1, otherNames: ["tomcat.test"], revision: "1", applyError: null, staged: false }}
        busy={false} versions={[]} lookup={() => {}} save={async () => false}
        folded={folded().has(row().site.id)}
        toggle={() => folded.set(folded().has(row().site.id) ? new Set() : new Set([row().site.id]))} />
      <SiteLinks site={row().site} />
    </View>}</Each>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
