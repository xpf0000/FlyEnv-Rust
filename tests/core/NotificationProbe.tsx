import { mount, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { BackendError } from "../../src/bridge"
import { fail as domainFailure } from "../../src/modules/Nginx/Store"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import { fail, message, messagePending, notice, notices, notify, pendingNotice } from "../../src/core/Notification"
import { locale } from "../../src/lang/index"

function summary() {
  const history = notices()
  const current = notice()
  return [
    current ? message(current) : "dismissed",
    current?.bad ? "error" : "info",
    history.length,
    history[history.length - 1]?.detail || "",
  ].join(" | ")
}

function Probe() {
  let finish: (() => void) | undefined
  return (
    <View class="flex-1 justify-end">
      <Button testID="pending" onPress={() => { finish = pendingNotice("busy") }}><Text>Pending</Text></Button>
      <Button testID="finish" onPress={() => finish?.()}><Text>Finish</Text></Button>
      <Button testID="task" onPress={() => messagePending("loading")}><Text>Task</Text></Button>
      <Button testID="saved" onPress={() => notify("saved", "example.conf")}><Text>Save</Text></Button>
      <Button
        testID="history"
        onPress={() => {
          for (let index = 0; index <= 60; index++) notify(undefined, String(index))
        }}
      >
        <Text>History</Text>
      </Button>
      <Button
        testID="error"
        onPress={() => domainFailure(new BackendError("portInUse", "bind() failed"))}
      >
        <Text>Error</Text>
      </Button>
      <Button testID="raw" onPress={() => fail("unstructured")}>
        <Text>Raw</Text>
      </Button>
      <Button
        testID="params"
        onPress={() => notify("packageChanged", undefined, false, { code: 17 })}
      >
        <Text>Parameters</Text>
      </Button>
      <Button testID="translate" onPress={() => locale.set("zh-CN")}>
        <Text>Translate</Text>
      </Button>
      <Button testID="dismiss" onPress={() => notice.set(null)}>
        <Text>Dismiss</Text>
      </Button>
      <Text>{summary()}</Text>
      <MessageLayer />
    </View>
  )
}

mount(() => <Window id="main">{Probe}</Window>)
