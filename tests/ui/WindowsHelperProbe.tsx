import { mount, setColorScheme, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { MessageLayer } from "../../src/components/UI/MessageLayer"
import { importSelected, exportPreview, onSelectedFileChoice } from "../../src/bridge/SelectedFiles"
import { BackendError, nativeFailure, onHelperUnavailable, type WindowsPrivilegeSnapshot as Snapshot } from "../../src/bridge"
import { WindowsChoice, WindowsSettings } from "../../src/components/FlyEnvHelper/Windows"
import { createWindowsPrivilege, privilegeError } from "../../src/components/FlyEnvHelper/WindowsController"
import { directoryWarning } from "../../src/components/LanguageProjects/Environment"
import { locale } from "../../src/lang"

function Probe() {
  const calls = signal("")
  const log = (name:string) => calls.update(value=>value+name+" ")
  let mode = ""
  const initial:Snapshot = {method:null,choiceVersion:0,elevated:false,revision:0,recovery:null,choiceId:null}
  let snapshot = {...initial}
  const owner = createWindowsPrivilege({
    snapshot:async()=>({...snapshot}),
    login:async(enabled, id)=>{
      log(id ? "resume-"+id : "local")
      if (mode==="login-unknown") throw new BackendError("helperUncertain","unknown")
      if (mode==="login-false") return false
      if (mode==="login-choice" && !id) {
        snapshot={...initial,choiceId:"login-0-1"}
        throw new BackendError("windowsLoginChoice",JSON.stringify({
          id:snapshot.choiceId,operation:"tools/setAutoStartWin",
          reason:{items:[{kind:"autoStartEnable",target:"FlyEnvStartup → C:\\FlyEnv.exe"}]},
        }))
      }
      return enabled
    },
    resumeFile: async (ticket, cancel) => {
      if (ticket !== "de".repeat(16)) throw Error("Invalid file authorization")
      if (cancel) return null
      log("write")
      if (mode === "file-lost") throw new BackendError("helperUncertain", "unknown")
      return JSON.stringify({ revision: "saved" })
    },
    save:async (method,choiceId)=>{
      log("save-" + method)
      if (mode === "save-fail") throw Error("Cannot save")
      if (choiceId && choiceId !== snapshot.choiceId) throw Error("Stale")
      snapshot = {...snapshot,method,revision:snapshot.revision+1,choiceVersion:1,recovery:null,choiceId:null}
      return snapshot
    },
    disable:async()=>{log("disable");if (mode === "disable-fail") throw Error("Task errors")},
    repair:async()=>{log("repair");return mode !== "repair-fail"},
    cancel:async(id)=>{log("cancel-"+id)},
    recover:async()=>{log("recover");return true},
  })
  const run = (name:string) => {
    calls.set("")
    mode = name
    if (name === "dark") { setColorScheme("dark"); locale.set("zh-CN");return }
    if (name === "first" || name === "save-fail") {
      snapshot={...snapshot,choiceId:"one",recovery:"C:\\Users\\Owner\\AppData\\Local\\FlyEnv-Native-PoC"}
      void owner.initialize().catch(privilegeError)
      void owner.initialize().catch(privilegeError)
    }
    if (name === "hosts" || name === "uncertain") {
      snapshot={...initial,choiceId:"hosts-0-1"}
      const operation = async () => {
        log("open")
        if (name === "uncertain") throw new BackendError("helperUncertain","no result")
        if (!snapshot.method) throw new BackendError("windowsHostsChoice",JSON.stringify({
          id:snapshot.choiceId,operation:"tools/writeFileByRoot",reason:{items:[{kind:"writeFileByRoot",target:"D:\\Windows\\System32\\drivers\\etc\\hosts"}]},
        }))
        log("write")
        return true
      }
      void owner.hosts(operation).catch(error=>log(error.code))
    }
    if (name.startsWith("shell-")) {
      snapshot={...initial,choiceId:"shell-0-4"}
      log("ordinary")
      const ticket="1234567890abcdef1234567890abcdef"
      const rejection=name==="shell-lost" ? new BackendError("helperUncertain","unknown") :
        new BackendError("windowsShellChoice",JSON.stringify({
          id:snapshot.choiceId,ticket,operation:"tools/installFlyEnvPowerShellIntegration",
          reason:{items:[
            {kind:"shellRuntime",target:"C:\\FlyEnv\\bin\\flyenv.ps1"},
            {kind:"shellProfile",target:"D:\\Docs\\WindowsPowerShell\\Microsoft.PowerShell_profile.ps1"},
            {kind:"shellProfile",target:"D:\\Docs\\PowerShell\\Profile.ps1"},
          ]},
        }))
      void owner.shell(rejection,async (bound,cancel)=>{
        if (bound!==ticket) throw new Error("invalid ticket")
        if (cancel) {
          log("withdraw")
          if (name==="shell-warning") throw new BackendError("windows_shell_directory_warning","Git Bash directory list unavailable")
          throw new BackendError("windows_choice_cancelled","withdrawn")
        }
        log("install")
        return true
      }, directoryWarning).catch(error=>log(error.code || "failed"))
    }
    if (name.startsWith("picked-")) {
      snapshot={...initial,choiceId:"file-0-6"}
      const image = ["picked-image", "picked-lost", "picked-dispatched"].includes(name)
      const kind = image ? "writeBufferBase64ByRoot" : "readFileByRoot"
      const ticket = "ba".repeat(16)
      onSelectedFileChoice(owner.picked)
      onHelperUnavailable(() => log("install"))
      const fail = (code: string, message = "unavailable") => Error(JSON.stringify({ code, message }))
      const pick = async (): Promise<never> => {
        log("picked")
        if (name === "picked-missing") throw fail("helperUnavailable")
        if (name === "picked-dispatched") throw nativeFailure(fail("helperUnavailable"))
        throw fail("windowsPickedFileChoice", JSON.stringify({
          id: snapshot.choiceId, ticket, operation: "tools/" + kind, reason: {
            items: [{ kind, target: image ? "C:\\Data\\app\\preview.png" : "C:\\Data\\app\\example.ini" }],
          },
        }))
      }
      const resume = async (received: string, cancel: boolean) => {
        if (received !== ticket) throw Error("Replaced selection")
        log(cancel ? "withdraw" : "resume")
        if (!cancel && name === "picked-lost") throw fail("helperUncertain", "unknown")
        if (!cancel && name === "picked-no-service") throw fail("helperUnavailable")
        return cancel ? null : image ? "" : "text"
      }
      const result = image ? exportPreview(pick, resume) : importSelected(pick, resume)
      void result.then(value => log(!value ? "cancelled" : image ? "published" : "imported"))
        .catch(error => log(error.code || "failed"))
    }
    if (name.startsWith("file-")) {
      snapshot = {...initial,choiceId:"file-0-5"}
      void owner.file(async () => {
        log("ordinary")
        if (name==="file-unknown") throw new BackendError("helperUncertain", "unknown")
        throw new BackendError("windowsFileChoice",JSON.stringify({
          id:snapshot.choiceId,ticket:"de".repeat(16),operation:"tools/writeFileByRoot",
          reason:{items:[{kind:"writeFileByRoot",target:"C:\\Data\\app\\php\\8.4\\php.ini"}]},
        }))
      }).then((result: { revision: string }) => log(result.revision)).catch(error => log(error.code || "failed"))
    }
    if (name.startsWith("certificate-")) {
      snapshot={...initial,choiceId:"certificate-0-1"}
      log("saved")
      void owner.certificate(async()=>{
        log("query")
        if (name==="certificate-unknown") throw new BackendError("helperUncertain","unknown")
        if (!snapshot.method) throw new BackendError("windowsCertificateChoice",JSON.stringify({
          id:snapshot.choiceId,operation:"host/sslAddTrustedCert",reason:{items:[{kind:"sslAddTrustedCert",target:"FlyEnv-Root-CA.crt"}]},
        }))
        log("import")
        return true
      }).catch(error=>log(error.code || "failed"))
    }
    if (name.startsWith("bind-")) {
      snapshot = {...initial,choiceId:"path-0-2"}
      void owner.command(async ()=>{
        log("prepare")
        if (name==="bind-unknown") throw new BackendError("helperUncertain","no result")
        throw new BackendError("windowsCommandChoice",JSON.stringify({
          id:snapshot.choiceId,operation:"tools/setSystemEnv",
          reason:{items:[{kind:"setSystemEnv",target:"FLYENV_ALIAS = C:\\FlyEnv\\alias"}]},
        }))
      },async id=>{ log("resume-"+id);return true }).catch(error=>log(error.code || "failed"))
    }
    if (name.startsWith("path-")) {
      snapshot = {...initial,choiceId:"path-0-1"}
      const update = async () => {
        log("path")
        if (name === "path-unknown") throw new BackendError("helperUncertain","result unknown")
        if (!snapshot.method) throw new BackendError("windowsPathChoice",JSON.stringify({
          id:snapshot.choiceId,operation:name==="path-invalid" ? "tools/writeFileByRoot" : "tools/setSystemPath",
          reason:{items:[{kind:"pathAdd",target:"C:\\FlyEnv\\bin"}]},
        }))
        log("updated")
        return true
      }
      void owner.machinePath(update).catch(error=>log(error.code || "failed"))
    }
    if (name.startsWith("login-")) {
      void owner.login(true,async value=>{log("persist-"+value)}).catch(error=>log(error.code || "failed"))
    }
    if (name === "merge") {
      const result=owner.select("helper")
      if(result===owner.select("helper"))log("merge")
      void owner.disable().catch(()=>log("busy"))
      void result.catch(privilegeError)
    }
    if (name === "legacy") owner.apply({...initial,method:"helper"})
    if (name === "admin") {snapshot = {...snapshot,elevated:true}; owner.apply(snapshot)}
    if (name === "stale") owner.apply({...initial,method:"uac",choiceVersion:1})
    if (name === "details") {
      void owner.showChoice({
        id:"details",operation:"not-allowed",reason:{items:[
          {kind:"setSystemEnv",target:"API_TOKEN = should-never-appear"},
          {kind:"pathAdd",target:"x\n\ty" + "a".repeat(4100)},
          ...Array.from({length:33},(_,i)=>({kind:"pathOrder" as const,target:"path " + i})),
        ]},
      })
    }
  }
  return <View class="flex-1 bg-background px-5">
    <WindowsSettings controller={owner} />
    <Text testID="state" class="text-foreground">{calls()+String(owner.method())+(owner.busy() ? " busy" : " idle")}</Text>
    <View class="flex-row flex-wrap gap-2">
      <Each of={["legacy","admin","first","details","save-fail","disable-fail","repair-fail","merge","stale","dark","hosts","uncertain","login-direct","login-choice","login-unknown","login-false","path-choice","path-unknown","path-invalid","bind-choice","bind-unknown","certificate-choice","certificate-unknown","file-choice","file-unknown","file-lost","picked-import","picked-image","picked-lost","picked-missing","picked-dispatched","picked-no-service","shell-choice","shell-lost","shell-warning"]} key={s=>s}>
        {name=><Action id={name()} label={name()} onPress={()=>run(name())} />}
      </Each>
    </View>
    <MessageLayer />
    <WindowsChoice controller={owner} />
  </View>
}
mount(()=><Window id="main">{Probe}</Window>)
