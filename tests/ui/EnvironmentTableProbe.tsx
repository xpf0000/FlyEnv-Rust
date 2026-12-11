import { mount } from "nsh"
import { Window } from "nsh/desktop"
import ServiceManager from "../../src/components/ServiceManager/Index"

const rows = [
  { installDir: "/a", version: "1", inEnvironment: true, inPath: true },
  { installDir: "/b", version: "2", inEnvironment: true, inPath: false },
  { installDir: "/legacy", version: "3", inPath: true },
].map((item) => ({ ...item, bin: item.installDir + "/tool", source: "Fixture" }))

mount(() => (
  <Window id="main">{() =>
    <ServiceManager provider={{
      name: "PATH",
      environment: true,
      installations: () => rows,
      selected: () => "",
      selectVersion() {},
      fetching: () => false,
      async scan() {},
    }} />
  }</Window>
))
