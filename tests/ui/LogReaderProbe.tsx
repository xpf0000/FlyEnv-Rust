import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { LogView } from "../../src/components/Log"

function Probe() {
  let content: string | null = null
  let refused = false
  const action = signal("")
  return (
    <View class="flex-1">
      <View class="flex-row">
        <Action
          id="create"
          label="Create"
          onPress={() => {
            content = ""
          }}
        />
        <Action
          id="append"
          label="Append"
          onPress={() => {
            content = "[warn] 非空日志"
          }}
        />
        <Action
          id="remove"
          label="Remove"
          onPress={() => {
            content = null
          }}
        />
        <Action
          id="deny"
          label="Toggle access"
          onPress={() => {
            refused = !refused
          }}
        />
        <Action id="load-wrapped" label="Load wrapped fixture" onPress={() => {
          content = Array.from({ length: 340 }, (_, index) =>
            "[warn] fixture-" + index + (index % 7 ? " brief" : " 包含重复长文字".repeat(40)),
          ).join("\n")
        }} />
        <Action id="long-line" label="One line" onPress={() => {
          content = "[warn] " + "wrapped text ".repeat(1500)
        }} />
        <Text>{action()}</Text>
      </View>
      <LogView
        editorId="fixture-log"
        label="Error Log"
        read={async (cursor) => {
          if (refused) throw Error("Read denied")
          return {
            path: "error.log",
            exists: content !== null,
            reset: !cursor || content === null,
            text: (content ?? "").slice(cursor?.offset ?? 0),
            cursor:
              content === null
                ? null
                : {
                    id: "1",
                    kind: "error",
                    anchor: "",
                    offset: content.length,
                  },
          }
        }}
        reveal={async () => {
          action.set("Revealed error.log")
        }}
        clear={async () => {
          content = ""
          action.set("Truncated error.log")
        }}
        fail={(error) => action.set(String(error))}
      />
    </View>
  )
}
mount(() => <Window id="main">{Probe}</Window>)
