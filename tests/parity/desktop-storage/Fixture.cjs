// Only the fixture needs Electron. Use the same file: origin, localForage
// driver, keys and StorageSetAsync envelope as the old desktop.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const { createRequire } = require('node:module')
const { mkdir, writeFile } = require('node:fs/promises')
const path = require('node:path')
const { app, BrowserWindow } = require('electron')

const original = path.resolve(__dirname, '../../../../FlyEnv')
const pin = 'c39c72dfa6bbfcd61c65fae29231b99460e8bc7c'
const home = process.env.FLYENV_IDB_FIXTURE
assert(path.isAbsolute(home) && (path.basename(home).startsWith('flyenv-idb-test-') ||
  (process.env.FLYENV_IDB_CASE === 'window' && path.basename(home).startsWith('flyenv-profile-'))))
assert.equal(process.env.HOME, home)
const profile = path.join(home, 'Library/Application Support/PhpWebStudy')
app.setPath('userData', profile)
app.setPath('sessionData', profile)
app.on('window-all-closed', () => {})

async function fixture(compact, scenario, home, files) {
  const { storage, put, set, migrateSettings } = window.fixture
  if (scenario === 'window') {
    const dir = home + '/Library/PhpWebStudy/app/bun/1.2.23'
    localStorage.setItem('PWS-HOST-TAB', 'tomcat')
    await storage.setItem('flyenv-bun-projects', [
      {id:'bun-legacy', path:home+'/demo', binBin:dir+'/bun', binPath:dir, binVersion:'1.2.23',
        comment:'旧版项目', runCommand:'bun run dev', typeFlag:'bun'}
    ])
    await put('flyenv-installed-version-notes', {
      [JSON.stringify(['bun','1.2.23',dir+'/bun',dir])]:'旧版备注'
    })
    return [location.origin,storage.driver(),storage.config().name, storage.config().storeName]
  }
  localStorage.setItem('PWS-HOST-TAB','php')
  localStorage.setItem('PWS-HOST-TAB','tomcat')
  localStorage.setItem('FlyEnv-Host-Log-Type','nginx-error')
  localStorage.setItem('PWS-CONF-STORE',JSON.stringify({types:{node:"common",nginx:"default",opensearch:"common","../bad":"common"},phpIniFiles:{test:'/not/opened'}}))
  localStorage.setItem('PWS-JSON-LeftStle',JSON.stringify({width:'720px',flex:'unset'}))
  localStorage.setItem('flyenv-init-time','1234567')
  localStorage.setItem('flyenv-license-alert-date','ignored')
  localStorage.removeItem('flyenv-license-alert-date')
  localStorage.setItem('localforage/flyenv-python-projects',JSON.stringify([{id:'stale-fallback',path:'/tmp/old-fallback'}]))
  localStorage.setItem('unrelated','not-a-FlyEnv-setting')
  set('flyenv-ai-custom-prompt',{lang:'中文',customPrompts:[{name:'测试📖'}]},60*60*24*365*100)
  set('fetchVerion-nodejs-all',['cached'],3600)
  const key = 'flyenv-bun-projects'
  await storage.createInstance({name:'other'}).setItem(key, [{id:'other-database'}])
  if (scenario === 'fallback-db' || scenario === 'fallback-locked') {
    return [location.origin,storage.driver(),storage.config().name,storage.config().storeName]
  }
  await storage.createInstance({storeName:'unrelated'}).setItem(key, [{id:'other-store'}])
  await storage.setItem('flyenv-ai-chat-list',{tab:1,data:{keep:"direct"}})
  await storage.setItem('flyenv-customer-module',[{typeFlag:'custom-one', moduleType:'one'}])
  await storage.setItem('flyenv-customer-module-cate',[{id:'one'}])
  for (const [module, bin] of Object.entries({postgresql:'pg_ctl', minio:'minio', consul:'consul',
         meilisearch:'meilisearch', rustfs:'rustfs', tomcat:'startup.sh'})) {
    const key = module === 'tomcat' ? 'flyenv-tomcat-server-root' : 'flyenv-'+module+'-storage-dir'
    if (scenario !== 'defaults') {
      await storage.setItem(key,{[home+'/dist/'+module+'/bin/'+bin]:home+'/external/'+module})
    }
  }
  const mysql1 = home+'/sql 1/bin/mysqld_safe', mysql2 = home+'/sql 2/bin/mysqld_safe'
  await storage.setItem('flyenv-mysql-manage-key',{
    userPassword:{[mysql1]:{root:'PRIVATE_FIXTURE_VALUE'},[mysql2]:{root:'FIXTURE_2'}},
    backupDir:{[mysql1]:home+'/backups'},
    databaseSaved:{[mysql1]:[{user:'root',database:'test',mark:'标记'}]}
  })
  if (scenario === 'inventory') {
    // The rest of the source inventory, including private records whose UI
    // has not been ported. No credential or executable is needed to save them.
    await storage.setItem('flyenv-app-env-dir',{bun:home+'/bin'})
    await storage.setItem('flyenv-mkcert-store',{mkcertBin:'',mkcertVersion:'',caroot:''})
    await storage.setItem('flyenv-podman-bin-dir',home+'/bin')
    await storage.setItem('app-php-disablefunctions',[])
    await storage.setItem('flyenv-user-github',{githubUser:null,githubLicense:[]})
    await storage.setItem('flyenv-ai-start-try-time',1700000000)
    await put('flyenv-dameng-settings',{
      port:5236,pageSize:8,extentSize:16,charset:1,caseSensitive:true,bufferMB:128,logSizeMB:256
    })
    await put('flyenv-mssql-settings',{port:1433,saPassword:''})
    await put('flyenv-plugin-mariadb-cluster-v1',{version:1,clusters:[]})
    localStorage.setItem('App-Feedback',JSON.stringify({country:'CN',email:'',sendTime:1700000000}))
    for (const key of ['FlyEnv-CodePlay-LeftStyle','FlyEnv-MarkdownPreview-LeftStyle']) {
      localStorage.setItem(key,JSON.stringify({width:'400px',flex:'unset'}))
    }
    localStorage.setItem('flyenv-licenses-post-message','sample')
    localStorage.setItem('flyenv-license-alert-date','2026-12-01')
    localStorage.setItem('FlyEnv-Checked-Proxy','true')
  }
  if (scenario.startsWith('llama') || scenario === 'inventory') {
    const first = {profile:{host:'localhost',port:8123,apiKeyFile:home+'/key-file',threads:3}}
    await put('flyenv-llama-cpp-settings',first)
    await put('flyenv-llama-cpp-models',files)
    if (scenario !== 'llama-v1') {
      const v2=migrateSettings({profile:{...first.profile,port:8310},selectedModel:files[1]},files)
      v2.revision=4
      if (scenario === 'llama-invalid') v2.schemaVersion=7
      await put('flyenv-llama-cpp-settings-v2',v2,scenario==='llama-expired' ? -120 : undefined)
    }
  }
  await storage.setItem('flyenv-app-theme','light')
  await storage.setItem('flyenv-search-history-key',{search:{port:['12345','8000'],process:['proc']}})
  await storage.setItem('flyenv-capturer-setup',{key:['Command','4'],dir:'/tmp/fixture',name:'sample',trialStartTime:123})
  await storage.setItem('flyenv-tools-imagecompress',{config:{png:true},trialStartTime:456})
  await put('flyenv-startup-groups',{groups:[{id:'grp',name:'Startup',createdAt:1714651189123,updatedAt:1724519452567,items:[
    {id:'a',type:'language-project',module:'bun',projectId:'first',projectPath:'/tmp/First App'},
    {id:'b',type:'service-version',module:'nginx',versionBin:'/synthetic/nginx',versionPath:'/synthetic'},
    {id:'c',type:'service-version',module:'tomcat',versionBin:'/tmp/tomcat/bin/startup.sh',versionPath:'/tmp/tomcat'}
  ]}],defaultStartupGroupId:'grp'})
  await put('flyenv-neo4j-java-bindings',{'/synthetic/neo4j':{javaHome:'/synthetic/JDK',javaMajor:21}})
  await put('flyenv-kafka-java-bindings',{'/synthetic/kafka':{javaHome:'/synthetic/JDK',javaMajor:'17'}})
  await put('flyenv-plugin-ai-memory-v1',{scope:'global'})
  await put('flyenv-plugin-command-shortcuts-v1',{version:1,folders:[]})
  await put('flyenv-cloudflare-tunnel-store',[{id:'sample',apiToken:'PRIVATE_FIXTURE_VALUE',
    tunnelId:'saved', tunnelName:'production', tunnelToken:'EPHEMERAL', accountId:'example',
    cloudflaredBin:'/tmp/synthetic/cloudflared', pid:'891',run:true, running:true,
    dns:[{id:'rec1',zoneName:'example.test',subdomain:'project',zoneId:'zone',
          protocol:'http',localService:'127.0.0.1:8000'}]}])
  await put('flyenv-podman-mirrors',['registry.example.test'])
  await put('flyenv-podman-compose-list',[{id:'compose-1',name:'Test',flag:'test',comment:'',paths:['/private/tmp/test.yml'],services:[],run:true}])
  await storage.setItem('flyenv-plugin-mysql-cluster-v1',{data:{secret:'expired'},expire:1})
  await storage.setItem('flyenv-malicious-projects',[{id:'do-not-run'}])
  await storage.setItem('flyenv-../bad-projects',[{id:'bad'}])
  await put('flyenv-opensearch-dev-mode',{' /tmp//old/OpenSearch/ ':true,'/tmp/new':false})
  await storage.setItem('flyenv-code-library',{langs:[],items:[{code:'hello'}]})
  await storage.setItem('flyenv-markdown-preview',{tabs:{'tab-1':{md:'内容'.repeat(60000),html:'end'}}})
  await storage.setItem(key, [{id:'superseded'}])
  const item = {typeFlag:'bun', id:'first', path:'/tmp/First App', projectPort:9333, comment:'中文 🌏',
    runCommand:'bun run dev', custom:{retained:true, numbers:{1:'one',30500:'number'}, extra:[1.25, null, -11, 'café']}}
  await storage.setItem(key, [item, {id:'second',path:'/tmp/second'}])
  await storage.setItem('flyenv-projects-dirs',['/tmp/First App','/tmp/second'])
  await storage.setItem('flyenv-python-projects',[{id:'delete-me',path:'/tmp/deleted'}])
  await storage.setItem('flyenv-java-projects',[{id:'old-java',path:'/tmp/old'}])
  await storage.setItem('flyenv-golang-projects',[{id:'legacy-go',path:'/tmp/server',binBin:'/tmp/go/bin/gofmt',binVersion:'1.24.0',binPath:'/tmp/go'}])
  await storage.setItem('flyenv-zig-projects',[{id:'long',path:'/tmp/zig',comment:'字'.repeat(7000)}])
  await put('flyenv-installed-version-notes',{
    [JSON.stringify(['bun','1.2.23','/tmp/Second/bin/bun','/tmp/Second'])]:'已验证',
    [JSON.stringify(['node','24.14.0','/tmp/node/bin/node','/tmp/node'])]:'node 24',
    [JSON.stringify(['nginx','1.25.1','/tmp/nginx/sbin/nginx','/tmp/nginx'])]:'old server',
    [JSON.stringify(['golang','1.24.0','/tmp/go/bin/gofmt','/tmp/go'])]:'go 1.24',
    [JSON.stringify(['mysql','8.4.6','/tmp/db/bin/mysqld_safe','/tmp/db'])]:'database',
    [JSON.stringify(['tomcat','11.0.2','/tmp/tomcat/bin/startup.sh','/tmp/tomcat'])]:'old launcher',
    [JSON.stringify(['tomcat','11.0.2','/tmp/second/bin/catalina.sh','/tmp/second'])]:'exact',
    [JSON.stringify(['tomcat','11.0.2','/tmp/second/bin/startup.sh','/tmp/second'])]:'do not overwrite',
    [JSON.stringify(['kafka','3.2.0','/tmp/kafka/bin/kafka-server-start.sh','/tmp/kafka'])]:'plugin',
    [JSON.stringify(['other','0.0','/tmp/other','/tmp'])]:'ignore'
  })
  {
    // Force a table flush. Later deletion and replacement must shadow the table.
    let text = ''
    let x = 301
    for (let i=0;i<40000;++i) {
      x = x * 48271 % 2147483647
      text += String.fromCharCode(32 + x%90)
    }
    await storage.setItem('flyenv-code-playground',{tabs:{'tab-1':{content:text.repeat(7)}}})
    if (compact) for (let i=0;i<150;++i) await storage.setItem('unrelated-data-'+i, text)
  }
  await storage.removeItem('flyenv-python-projects')
  await storage.setItem('flyenv-java-projects',[{id:'latest-java',path:'/tmp/latest'}])
  if (scenario === 'bad-shapes') {
    localStorage.setItem('PWS-CONF-STORE','[]')
    await put('flyenv-startup-groups',{groups:[],defaultStartupGroupId:123})
    await storage.setItem('flyenv-search-history-key',3)
    await storage.setItem('flyenv-java-projects',[{id:null,path:'/tmp/demo',configPath:null}])
  }
  if (scenario === 'oversize') {
    await storage.setItem('flyenv-java-projects',[{id:'large',path:'/tmp/example',comment:'a'.repeat(9*1024*1024)}])
    await put('flyenv-startup-groups',[])
  }
  if (scenario === 'empty') await storage.clear()
  if (scenario === 'partial') {
    await put('flyenv-podman-compose-list',[{paths:'bad-list'}])
    await storage.setItem('flyenv-java-projects',[{id:'missing'}])
  }
  return [location.origin,storage.driver(),storage.config().name, storage.config().storeName]
}

async function main() {
  const { build } = createRequire(path.join(original, 'package.json'))('esbuild')
  const read = name => execFileSync('git',['-C',original,'show',pin+':'+name], {encoding:'utf8'})
  const bundle = await build({stdin:{loader:'ts',resolveDir:original,contents:
    "import {StorageSetAsync,StorageSet} from './src/render/util/Storage';"+
    "import {migrateSettings} from './plugins/llamacpp/render/profiles';"+
    "import storage from 'localforage'; window.fixture={storage,put:StorageSetAsync,set:StorageSet,migrateSettings};"},
    plugins:[{name:'pinned',setup(b){
      b.onLoad({filter:/\.ts$/},({path:file})=>({
        contents:read(path.relative(original,file)),loader:'ts',resolveDir:path.dirname(file)
      }))
    }}],bundle:true,write:false,platform:'browser'})
  const files = []
  if (['llama','llama-unknown'].includes(process.env.FLYENV_IDB_CASE)) {
    const models = path.join(home,'Library/PhpWebStudy/server/llama-cpp/models')
    await mkdir(models,{recursive:true})
    const n = (x,len=8) => {const a = Buffer.alloc(len);a.writeUInt32LE(x);return a}
    const s = x => Buffer.concat([n(x.length),Buffer.from(x)])
    const gguf = Buffer.concat([Buffer.from('GGUF'),n(3,4),n(2),n(1),s('general.architecture'),n(8,4),s('llama'),
      ...['token_embd.weight','blk.0.attn.weight'].flatMap(k=>[s(k),n(1,4),n(1),n(0,4),n(0)])])
    for (const name of ['first.gguf','second.gguf']) {
      const localPath=path.join(models,name)
      const hash=require('node:crypto').createHash('sha256').update(localPath).digest('hex').slice(0,20)
      await writeFile(process.env.FLYENV_IDB_CASE === 'llama' ? localPath : localPath.replace('.gguf','.offline'),gguf)
      files.push({repoId:'local/'+hash,revision:'local',path:name,localPath,size:gguf.length})
    }
    files.sort((a,b)=>a.repoId>b.repoId ? -1 : 1)
  }
  await app.whenReady()
  const page = path.join(home,'original-renderer/index.html')
  await mkdir(path.dirname(page),{recursive:true})
  await writeFile(page, '<title>Isolated FlyEnv desktop store</title>')
  const window = new BrowserWindow({ show:false, webPreferences:{sandbox:true} })
  try {
    await window.loadFile(page)
    await window.webContents.executeJavaScript(bundle.outputFiles[0].text)
    const result = await window.webContents.executeJavaScript('('+fixture+')('+!!process.env.FLYENV_IDB_FLUSH+','+JSON.stringify(process.env.FLYENV_IDB_CASE||'log')+','+JSON.stringify(home)+','+JSON.stringify(files)+')')
    assert.deepEqual(result,['file://','asyncStorage','localforage','keyvaluepairs'])
    console.log('PASS Electron',process.versions.electron,'file:// localforage/keyvaluepairs')
  } finally {
    window.destroy()
  }
}
main().then(()=>app.quit(),error=>{ console.error(error); app.exit(1) })
