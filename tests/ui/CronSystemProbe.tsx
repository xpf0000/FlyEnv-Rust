import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { createCronModule } from "../../src/modules/Cron/Module"
import type { Job, Operations, SystemTask } from "../../src/modules/Cron/Wire"

function Probe() {
  const trace = signal("ready")
  let listCount = 0
  let revision = 0
  let jobs:Job[] = [{
    id:"fixture",hostId:null,scope:"global",draft:{name:"Fixture task",schedule:"*/5 * * * *",command:"printf fixture",enabled:false},
    systemRegistered:false,systemError:null,nextRunTime:0,lastRunTime:null,lastExitCode:null,
  }]
  const snapshot=() => ({revision:String(revision),jobs})
  const row=(managed:boolean):SystemTask=>({
    id:managed?"flyenv:fixture":"line:private:0",platform:"unix",state:"Enabled",enabled:true,isFlyEnv:managed,
    jobId:managed?"fixture":null,name:managed?"FlyEnv-Cron-fixture":"echo outside",fullName:"fixture",schedule:"@daily",
    command:managed?"private-wrapper":"echo outside",nextRunTime:0,raw:"fixture",
  })
  const specific = async <K extends keyof Operations>(name: K, args: Operations[K]["args"]):Promise<Operations[K]["result"]> => {
    if(name==="jobs")return snapshot()
    if(name==="systemTasks"){
      if(++listCount===1)throw Error("Fixture crontab permission denied")
      return {revision:"fixture",tasks:[row(false),...(jobs[0]?.systemRegistered?[row(true)]:[])]}
    }
    if(name==="saveJob"){
      const request=args as Operations["saveJob"]["args"]
      if(!request.applySystem)throw Error("Missing explicit confirmation")
      const draft=request.draft
      jobs=[{...jobs[0],draft,systemRegistered:draft.enabled}]
      revision++; trace.set("confirmed writes "+revision)
      return snapshot()
    }
    throw Error("Unexpected fixture call")
  }
  const module=createCronModule({specific}, async () => false)
  void module.initialize?.()
  return <View class="flex-1 p-3"><Text>{trace()}</Text>{module.page?.()}</View>
}
mount(()=><Window id="main">{Probe}</Window>)
