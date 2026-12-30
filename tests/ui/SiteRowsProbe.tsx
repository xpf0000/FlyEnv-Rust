import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { SiteCells, SiteLinks, siteActions, siteRows } from "../../src/modules/Hosts/SiteRows"
import type { Site } from "../../src/modules/Hosts/Wire"
import { Field } from "../../src/components/UI"

const image = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
const site = (id: string, name: string, port: number, mark: string): Site => ({
  id, name, alias: "first.test\nsecond.test", root: "/srv/site", httpPort: port,
  httpsPort: 443, useSsl: true, cert: "/cert", key: "/key", phpBin: null, details: { mark },
})

function Probe() {
  const rows = [site("a", "a.b.test", 8080, "child"), {...site("b", "b.test", 80, "first"), apachePort:80, apacheHttpsPort:443, useSsl:false},
    site("c", "b.test", 9090, "second"), site("d", "nested.a.b.test", 8082, "nested")]
  const folded = signal(new Set<string>())
  const query = signal("")
  const requests = signal<string[]>([])
  const linked = signal<Site | undefined>(undefined)
  const visible = () => siteRows(rows, query(), folded())
  return <View class="flex-1 gap-3">
    <Field id="filter" placeholder="" value={query()} onChange={query.set} />
    <Text>{visible().map(row => row.site.id + row.depth).join(",")}</Text>
    <Each of={visible()} key={row => row.site.id}>{row => <View class="flex-row">
      <SiteCells row={row()} snapshot={{ items: rows, total: rows.length + 1, otherNames: ["tomcat.test"], revision: "1", applyError: null, staged: false }}
        links={() => linked.set(row().site)}
        primary={{active:true, enabled:true, prefix:"http://", suffix:":"+row().site.httpPort, visit() {}}}
        actions={siteActions({
          load:async (...args) => { requests.set([...requests(),"load " + args.join(" ")]); return image },
          save:async (...args) => { requests.set([...requests(),"save " + args.join(" ")]) },
          reveal:async () => true,
        })}
        busy={false} versions={[]} lookup={() => {}} save={async () => false}
        folded={folded().has(row().site.id)}
        toggle={() => folded.set(folded().has(row().site.id) ? new Set() : new Set([row().site.id]))} />
    </View>}</Each>
    <Each of={requests()}>{row => <Text>{row()}</Text>}</Each>
    <If when={!!linked()}><SiteLinks site={linked()!} apache={true} close={() => linked.set(undefined)} /></If>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
