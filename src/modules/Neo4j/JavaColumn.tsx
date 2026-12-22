import { computed, createAnimatedValue, Image, OffscreenCanvas, reduceMotion, signal, Text, View } from "nsh"
import { Button, Select } from "nsh/base"
import arrowDown from "../../../assets/icons/element-plus/ArrowDown.svg"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import type { JavaBindings, JavaCandidate, Operations } from "./Wire"

function supportedJava(version: string): number[] {
  const release = /^(\d+)\.(\d+)\.\d+$/.exec(version)
  if (!release) return []
  const major = Number(release[1])
  const minor = Number(release[2])
  if (major < 5 || (major === 5 && minor < 23)) return []
  if (release[1].length === 4 && release[2].length === 2) {
    if (major > 2025 || (major === 2025 && minor >= 10)) return [21, 25]
    if (major === 2025 && minor >= 1) return [21]
  }
  return [17, 21]
}

function versionParts(version: string) {
  return version.trim().replace(/_/g, ".").replace(/[^\d.].*$/, "").split(".").map(Number)
}

function compareJava(a: JavaCandidate, b: JavaCandidate) {
  if (a.major !== b.major) return b.major - a.major
  const first = versionParts(a.version)
  const second = versionParts(b.version)
  for (let part = 0; part < Math.max(first.length, second.length); part++) {
    const difference = (second[part] || 0) - (first[part] || 0)
    if (difference) return difference
  }
  return a.home.localeCompare(b.home)
}

const cell = "w-full flex-row items-center justify-center gap-2"
const placeholder = "Select Java"

export function UnsupportedVersion() {
  return <View class={cell}>
    <Text class="text-xs text-red-400">Unsupported Neo4j version</Text>
  </View>
}

export function createJavaColumn(client: ModuleClient<Installation, Operations>, current: () => boolean,
  locked: (bin: string) => boolean, openJava: () => void) {
  const catalog = signal<JavaBindings | null>(null)
  const unavailable = signal(false)
  const pending = signal<Set<string>>(new Set())
  let revision = 0
  let flight: Promise<void> | undefined
  const measurement = new OffscreenCanvas(1, 1).getContext("2d")
  measurement.font = "14px system-ui"

  const refresh = async (force = false) => {
    if (flight) {
      if (!force) return flight
      await flight
      if (!current()) return
    }
    const before = revision
    flight = client.specific("javaBindings", force ? { refresh: true } : {}).then(snapshot => {
      if (!current() || before !== revision) return
      catalog.set(snapshot)
      unavailable.set(false)
    }).catch(error => {
      if (!current()) return
      unavailable.set(true)
      fail(error)
    }).finally(() => {
      flight = undefined
      if (current() && before !== revision) void refresh()
    })
    return flight
  }

  const update = async (bin: string, javaHome: string) => {
    const active = pending()
    if (!current() || locked(bin) || active.has(bin)) return
    pending.set(new Set(active).add(bin))
    try {
      const binding = await client.specific("setJavaBinding", { bin, javaHome })
      if (!current()) return
      revision++
      const before = catalog()
      if (before) catalog.set({ ...before, bindings: { ...before.bindings, [bin]: binding } })
    } catch (error) {
      if (current()) fail(error)
    } finally {
      if (current()) {
        const remaining = new Set(pending())
        remaining.delete(bin)
        pending.set(remaining)
      }
    }
  }

  function JavaCell(p: { installation: Installation }) {
    const supported = supportedJava(p.installation.version)
    if (!supported.length) return <UnsupportedVersion />
    const bin = p.installation.bin
    const id = encodeURIComponent(bin)
    const arrowAngle = createAnimatedValue(0)
    const choices = computed(() => (catalog()?.candidates ?? [])
      .filter(candidate => supported.includes(candidate.major))
      .sort(compareJava)
      .map(candidate => ({ value: candidate.home, title: `Java ${candidate.major} · ${candidate.home}` })))
    const popupWidth = computed(() => choices().reduce((width, choice) =>
      Math.max(width, Math.ceil(measurement.measureText(choice.title).width) + 42), 134))
    const value = () => catalog()?.bindings[bin]?.javaHome ?? null
    return <View class={cell}>
      <If when={!!catalog()} else={<Text class="text-xs text-muted-foreground">
        {t(unavailable() ? "unavailable" : "loading")}
      </Text>}>
        <If when={choices().length > 0} else={
          <Button testID={"neo4j-install-java-" + id} class="h-6 justify-center"
            onPress={openJava}>
            <Text class="text-sm text-warning">Install compatible Java</Text>
          </Button>
        }>
          <Select testID={"neo4j-java-" + id} accessibilityLabel={placeholder}
            items={choices()} value={value()} placeholder={placeholder}
            disabled={locked(bin) || pending().has(bin)}
            onOpenChange={({ open }) => {
              const angle = open ? 180 : 0
              if (reduceMotion()) arrowAngle.set(angle)
              else void arrowAngle.timing(angle, { duration: 300, easing: "ease" })
            }}
            cover={false} offset={12}
            popupClass="rounded border border-border bg-popover py-[6px] shadow-md"
            popupStyle={{ width: popupWidth() }}
            itemClass="h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
            renderItem={item => <Text testID={"neo4j-java-choice-" + encodeURIComponent(item.value)}
              style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{item.title}</Text>}
            onChange={({ value }) => {
              if (choices().some(choice => choice.value === value) && value) void update(bin, value)
            }}
            trigger={<View class="h-6 w-[134px] flex-row items-center gap-2 rounded border border-form-border bg-dialog px-2 hover:border-primary disabled:bg-muted">
              <Text class={"flex-1 text-xs " + (value() ? "text-foreground" : "text-muted-foreground")}
                style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>
                {choices().find(choice => choice.value === value())?.title ?? placeholder}
              </Text>
              <Image src={arrowDown} class="size-3 tint-muted-foreground" style={{ rotate: arrowAngle }} />
            </View>} />
        </If>
      </If>
    </View>
  }

  return { refresh, busy: () => pending().size > 0, content: (installation: Installation) => <JavaCell installation={installation} /> }
}
