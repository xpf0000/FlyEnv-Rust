import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import type { BrewUpgradePreview } from "../../src/bridge/Wire"
import { Action } from "../../src/components/UI"
import { UpgradeDialog } from "../../src/components/VersionManager/brew/UpgradeDialog"
import { locale } from "../../src/lang"

// Same inputs as tests/parity/original-renderer/upgrade-adapters.mjs, with no native operations.
const cases = ["composer", "php", "zh", "patch", "many", "mariadb"] as const
type Scenario = typeof cases[number]
function preview(scenario: Scenario): BrewUpgradePreview {
  if (scenario === "mariadb") {
    const value = preview("composer")
    const cellar = value.snapshot.identity.cellar
    value.module = "mariadb"
    Object.assign(value.snapshot, {
      formula: "homebrew/core/mariadb", installedVersions: ["12.3.2"], availableVersion: "13.1.2",
      kegs: [cellar + "/mariadb/12.3.2"], affectedRacks: [cellar + "/mariadb", cellar + "/mysql"],
      conflicts: [{ formula: "homebrew/core/mysql", version: "9.6.0" }],
    })
    return value
  }
  const composer = scenario === "composer"
  const module = composer ? "composer" : "php"
  const prefix = "/opt/homebrew"
  const cellar = prefix + "/Cellar"
  const installedVersions = composer ? ["2.8.7"] : ["8.4.1", "8.4.2"]
  const others = composer ? [] : scenario === "many"
    ? Array.from({ length: 100 }, (_, i) => "dependency-" + i)
    : ["mariadb", "icu4c@78"]
  return {
    previewId: "private-preview-" + scenario,
    module,
    snapshot: {
      identity: { bin: prefix + "/bin/brew", prefix, cellar, arch: "arm64" },
      formula: "homebrew/core/" + module,
      tap: "homebrew/core",
      installedVersions,
      availableVersion: composer ? "2.9.0" : scenario === "patch" ? "8.4.23" : "8.5.12",
      kegs: installedVersions.map(v => cellar + "/" + module + "/" + v),
      affectedRacks: [module, ...others].map(name => cellar + "/" + name),
      pinned: false, outdated: true, eligible: true, fingerprint: "private-snapshot",
    },
    targets: composer ? [] : Array.from({ length: scenario === "many" ? 40 : 1 }, (_, i) => ({
      module, pid: 1234 + i, generation: 1, version: "8.4.2",
      bin: cellar + "/php/8.4.2/sbin/php-fpm" + (i ? "-" + i : ""),
    })),
  }
}

function Probe() {
  const current = signal(preview("composer"))
  const open = signal(false)
  const decisions = signal<string[]>([])
  const finish = (decision: string) => {
    decisions.update(all => [...all, decision])
    open.set(false)
  }
  return (
    <View class="flex-1 bg-background">
      <If when={!open()}>
        <Each of={cases} key={name => name}>
          {name => <Action label={name()} id={name()} onPress={() => {
            locale.set(name() === "zh" || name() === "mariadb" ? "zh-CN" : "en")
            current.set(preview(name()))
            open.set(true)
          }} />}
        </Each>
        <Text>{"decisions " + decisions().join(",")}</Text>
      </If>
      <If when={open()}>
        <UpgradeDialog preview={current()} warnSeries={current().module === "php"}
          cancel={() => finish("cancel")} confirm={keep => finish(keep ? "keep" : "automatic")} />
      </If>
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
