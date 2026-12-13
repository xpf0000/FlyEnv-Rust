import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { locale } from "../../src/lang"
import { DisabledFunctions } from "../../src/modules/PHP/DisabledFunctions"

// The visible prefix of the original candidate list and one php.ini-only function.
const initial = [
  "exec", "system", "passthru", "shell_exec", "proc_open", "popen", "pcntl_exec", "pcntl_alarm",
  "pcntl_fork", "pcntl_waitpid", "pcntl_wait", "pcntl_wifexited", "pcntl_wifstopped", "pcntl_wifsignaled",
]

function Probe() {
  const visible = signal(false)
  const selected = signal(["exec", "hidden_fixture"])
  const candidates = signal(initial)
  const history = signal<string[]>([])
  const record = (message: string) => history.update(items => [...items, message])
  const failures = new Set<string>()
  const check = (operation: string) => {
    if (failures.delete(operation)) throw new Error("Failed " + operation)
  }
  const show = (mode: string) => {
    locale.set(mode === "zh" ? "zh-CN" : "en")
    if (mode === "fail") {
      for (const op of ["read", "save", "candidates"]) failures.add(op)
    }
    visible.set(true)
  }
  return <View class="flex-1 bg-background">
    <If when={visible()} else={
      <>
        <Each of={["en", "zh", "fail"]}>
          {mode => <Action id={mode()} label={mode()} onPress={() => show(mode())} />}
        </Each>
        <Each of={history()}>{message => <Text>{message()}</Text>}</Each>
        <Text>{"Events " + history().length}</Text>
      </>
    }>
      <DisabledFunctions
        title={(locale() === "zh-CN" ? "禁用函数" : "Disable Functions") + " - 8.4.23 - /private/tmp/flyenv-php/php-8.4.23"}
        close={() => visible.set(false)}
        openIni={() => record("Opened " + selected().join(","))}
        read={async () => {
          check("read")
          return { candidates: candidates(), selected: selected() }
        }}
        save={async next => {
          check("save")
          selected.set(next)
          record("Saved " + next.join(","))
        }}
        saveCandidates={async next => {
          check("candidates")
          candidates.set(next)
          record("First " + next[0])
        }} />
    </If>
  </View>
}

mount(() => <Window id="main">{Probe}</Window>)
