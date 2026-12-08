import { mount } from "nsh"
import { Application, Window } from "nsh/desktop"
import AppShell from "./src/app/AppShell"
import { modules, sessions, requestExit, closeSessions } from "./src/app/Composition"

Application.on("quitRequest", () => { void requestExit() })
Application.on("quit", async () => { await closeSessions() })

mount(() => (
    <Window id="main" title="FlyEnv Native PoC" defaultSize={{ width: 1200, height: 800 }}
        titleBar={{ style: "hidden", height: 36 }} closeOnPress={false}
        onClosePress={() => { void requestExit() }} restoreBounds>
        <AppShell modules={modules} sessions={sessions} requestExit={requestExit}/>
    </Window>
))
