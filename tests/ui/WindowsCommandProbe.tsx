import { mount, platform, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { AppModules } from "../../src/core/AppModules"
import { createPhpModules } from "../../src/modules/PHP/Module"
import { createErlangModule } from "../../src/modules/Erlang/Module"
import { createBunModule } from "../../src/modules/Bun/Module"
import { createDenoModule } from "../../src/modules/Deno/Module"
import { createDotNetModule } from "../../src/modules/DotNet/Module"
import { createRubyModule } from "../../src/modules/Ruby/Module"
import { createPerlModule } from "../../src/modules/Perl/Module"
import { createRustModule } from "../../src/modules/Rust/Module"
import { createZigModule } from "../../src/modules/Zig/Module"
import { createRoadRunnerModule } from "../../src/modules/RoadRunner/Module"
import { createSwooleCliModule } from "../../src/modules/SwooleCli/Module"
import { createFlutterModule } from "../../src/modules/Flutter/Module"
import { createGradleModule } from "../../src/modules/Gradle/Module"
import { createComposerTab } from "../../src/modules/Composer/Module"
import { TerminalSessions } from "../../src/components/Terminal/Sessions"
import ServiceManager from "../../src/components/ServiceManager/Index"
import { commands } from "../../src/components/ServiceManager/Commands"
import { Action } from "../../src/components/UI"
import { locale } from "../../src/lang"

function Probe() {
  locale.set("en")
  const sessions = new TerminalSessions(()=>{})
  const programs = new AppModules("Windows",[
    ...createPhpModules(()=>"php",sessions,()=>{},(current,rows)=>createComposerTab(sessions,current,rows)),
    createErlangModule(sessions,()=>{}),
    createBunModule(()=>{}),
    createDenoModule(sessions,()=>{}),
    createDotNetModule(sessions,()=>{}),
    createRubyModule(sessions,()=>{}),
    createPerlModule(sessions,()=>{}),
    createRustModule(sessions,()=>{}),
    createZigModule(sessions,()=>{}),
    createRoadRunnerModule(()=>{},async()=>[]),
    createSwooleCliModule(()=>{}),
    createFlutterModule(()=>{}),
    createGradleModule(sessions,()=>{throw Error("No Windows SDKMAN")}),
  ])
  const local=["php-fpm","gradle"].filter(name=>{
    const mod=programs.get(name)
    return !!mod?.page && mod.capabilities?.join(",")==="installations" && !mod.groupControl
  })
  const ids=["php","erlang","bun","deno","dotnet","ruby","perl","rust","zig","roadrunner","swoole-cli","flutter"].filter(name=>{
    const mod=programs.get(name)
    return !!mod?.page && !!mod.groupControl && !!mod.startupTargets && !!mod.service &&
      mod.capabilities?.join(",")==="installations,projectServices,config,logs"
  })
  const active=signal("")
  const row={bin:"C:\\App\\php\\php-cgi.exe",installDir:"C:\\App\\php",source:"PoC",version:"8.4.2"}
  const ready=signal(false)
  const provider={
    moduleId:"php",name:"PHP",installations:()=>[row],selected:()=>"",selectVersion:()=>{},
    fetching:()=>false,scan:async()=>{},environment:true,aliases:true,
  }
  async function show(){
    const listed={revision:"1",isolated:false,managed:["c:\\app\\php"],inherited:[],completed:[],failures:[],
      aliases:[{id:"f17a8c29",bin:row.bin,name:"php84",path:"C:\\Work\\alias\\php84.bat"}],refreshError:null}
    commands.state.set(listed)
    // Use a confirmed in-memory receipt to seed the regular reader cooldown.
    await commands.change(row.bin,async()=>listed)
    commands.unavailable.set(true)
    ready.set(true)
  }
  return <View class="flex-1 p-5">
    <Text>{platform.os+" "+local.join(",")+" "+ids.length}</Text>
    <If when={!ready()}>
      <View class="flex-row flex-wrap gap-1">
        <Each of={ids} key={id=>id}>{id=>
          <Action id={"show-"+id()} label={id()} onPress={()=>active.set(id())} />
        }</Each>
        <Action id="show" label="List" onPress={()=>void show()} />
      </View>
      <Each of={ids.filter(name=>name===active())} key={id=>id}>{id=>{
        const Page=programs.get(id())!.page!
        return <View class="min-h-0 flex-1" testID={"opened-"+id()}><Page /></View>
      }}</Each>
    </If>
    <If when={ready()}><ServiceManager provider={provider}/></If>
  </View>
}
mount(()=><Window id="main">{Probe}</Window>)
