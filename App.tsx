import { mount } from "nsh"
import { Application, Window } from "nsh/desktop"
import { FlyEnv } from "flyenv-native"
import FlyEnvApp, { requestExit } from "./src/FlyEnv"

Application.on("quitRequest", () => { void requestExit() })
Application.on("quit", async () => { await FlyEnv.request("terminal.closeAll", "{}") })

mount(() => (
    <Window id="main" title="FlyEnv Native PoC" defaultSize={{ width: 1200, height: 800 }}
        titleBar={{ style: "hidden", height: 36 }} closeOnPress={false}
        onClosePress={() => { void requestExit() }} restoreBounds>
        {FlyEnvApp}
    </Window>
))
