const a=require('node:assert/strict'), path=require('node:path'), cp=require('node:child_process')
const req=require('node:module').createRequire(path.resolve('package.json')), ts=req('typescript')
const src=file=>cp.execFileSync('git',['show','c39c72d:src/render/components/RoadRunner/'+file],{encoding:'utf8'})
const files=new Map()
let saved
const deps={'@/util/path-browserify':path.posix,vue:{computed:f=>({get value(){return f()}}),watch(){},onMounted(){},ref:value=>({value})},'@/util/AsyncComponent':{AsyncComponentSetup:()=>({show:{},callback:x=>saved=x})},'lodash-es':{merge:Object.assign},'@/util/NodeFn':{fs:{existsSync:k=>files.has(k),readFile:k=>files.get(k),writeFile:(k,v)=>files.set(k,v)}},'@/util/Element':{MessageError:m=>{throw Error(m)}},'@/util/Index':{uuid:()=>1},'@/store/brew':{BrewStore:()=>({module:()=>({installed:[]})})}}
function run(source) {
 const out={}
 const js=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.CommonJS}}).outputText
 Function('exports','require','defineProps','defineExpose',js)(out,m=>deps[m],()=>({isEdit:false,edit:{}}),()=>{})
 return out
}
const p=deps['./project']=run(src('project.ts'))
const edit=run(src('ProjectEdit.vue').split('<script lang="ts" setup>')[1].split('</script>')[0]+'\nexport {item,applyProjectPath,onPresetChange,doSave,createConfigFile,refreshGeneratedValues,needsPHP,usesConfigFile}')
;(async()=>{
 const v=edit.item.value
 a.equal(v.projectPort,3000)
 a.equal(v.roadRunnerPreset,'php-worker')
 a.equal(v.runCommand,'rr serve -c .rr.yaml -w .')
 files.set('/demo/rr.json','{"address":"localhost:2222"}')
 files.set('/demo/.rr.yml','http:\n  address: "localhost:9001" # keep\n  command: keep\n  address: 7890\n')
 await edit.applyProjectPath('/demo')
 a.equal(v.roadRunnerPreset,'existing')
 a.equal(v.roadRunnerConfigManaged,false)
 a.equal(v.projectPort,9001)
 a.equal(v.runCommand,'rr serve -c .rr.yml -w .')
 v.projectPort=9900
 await edit.doSave()
 a.equal(saved.configPath[0].path,'/demo/.rr.yml')
 a.equal(files.get('/demo/.rr.yml'),'http:\n  address: "localhost:9900" # keep\n  command: keep\n  address: 7890\n')
 v.roadRunnerPreset='php-worker'
 v.roadRunnerPHPBin="/PHP O'Neil/php"
 edit.onPresetChange()
 await edit.createConfigFile()
 a.match(files.get('/demo/.rr.yml'),/O''Neil.*worker.php/)
 v.roadRunnerPreset='laravel-octane'
 edit.onPresetChange()
 a.equal(v.roadRunnerConfigPath,'')
 a.equal(v.configPath.length,0)
 a.equal(edit.needsPHP.value,true)
 a.equal(edit.usesConfigFile.value,false)
 a.equal(v.runCommand,'"'+v.roadRunnerPHPBin+'" artisan octane:start --server=roadrunner --host=127.0.0.1 --port=9900')
 v.roadRunnerPreset='custom'
 v.runCommand='my command'
 edit.onPresetChange()
 await edit.doSave()
 a.equal(saved.runCommand,'my command')
 v.roadRunnerPreset='fileserver'
 edit.onPresetChange()
 await edit.doSave()
 a.equal(files.get('/demo/.rr.yaml'),p.roadRunnerFileserverConfig(9900))
 a.equal(p.extractRoadRunnerConfigPort(files.get('/demo/rr.json')),undefined)
 a.equal(p.roadRunnerServeCommand('/demo','/other config/a.yml'),'rr serve -c "/other config/a.yml" -w .')
 console.log('PASS RoadRunner c39c72d five presets, config discovery, writes, quoting, JSON boundary')
})().catch(e=>{console.error(e);process.exitCode=1})
