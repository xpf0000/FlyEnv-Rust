import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { ComposeBuilder } from "../../src/modules/Podman/Builder/Index"
import type { BuilderApi } from "../../src/modules/Podman/Builder/Model"

function Probe() {
  const open = signal(true)
  const saved = signal("")
  let attempts = 0
  const api: BuilderApi = {
    tags: () => ({ nginx: ["1.27", "1.28"] }),
    mirrors: () => ["registry.test"],
    zone: () => "Asia/Shanghai",
    choose: async (kind) => (kind === "compose" ? "/sample/docker-compose.yml" : "/sample/www"),
    subdirs: async (root) => (root === "/sample/www" ? ["public"] : []),
    preview: async (json) => {
      const doc = JSON.parse(json)
      if (doc.networks || Object.keys(doc.services).length !== 1)
        throw new Error("Expected single service")
      return doc.services.nginx.image
    },
    save: async (request) => {
      if (++attempts === 1) return false
      const services = JSON.parse(request.json).services
      saved.set(
        [
          request.name,
          request.flag,
          services.nginx.image,
          services.nginx.volumes[0].source,
          request.files.length,
        ].join("|"),
      )
    },
  }
  return (
    <View class="flex-1 bg-background">
      <If when={open()} else={<Text>{saved() || "cancelled"}</Text>}>
        <ComposeBuilder api={api} close={() => open.set(false)} />
      </If>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
