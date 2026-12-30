import { build } from "vite"
import vue from "@vitejs/plugin-vue"
import jsx from "@vitejs/plugin-vue-jsx"
import { resolve } from "node:path"
import { readFileSync } from "node:fs"
const elasticsearch = process.env.FLYENV_CAPTURE_VIEWS === "elasticsearch"
const mailpit = process.env.FLYENV_CAPTURE_VIEWS === "mailpit"
const minio = process.env.FLYENV_CAPTURE_VIEWS === "minio"
const memcached = process.env.FLYENV_CAPTURE_VIEWS === "memcached"
const installedFixture = elasticsearch || mailpit || minio || memcached
const installedAdapters = resolve(process.env.FLYENV_CAPTURE_VIEWS + "-adapters.mjs")
const mysqlFamily = process.env.FLYENV_CAPTURE_VIEWS === "mysql-family"
const apacheHosts = process.env.FLYENV_CAPTURE_VIEWS === "apache-hosts"
const vhosts = apacheHosts && JSON.parse(readFileSync("host-rows.json", "utf8")).vhosts
const portKill = process.env.FLYENV_CAPTURE_VIEWS === "port-kill"
const windowsEnv = process.env.FLYENV_CAPTURE_VIEWS === "windows-env"
const tools = process.env.FLYENV_CAPTURE_VIEWS === "tools" || portKill || windowsEnv
const tomcat = process.env.FLYENV_CAPTURE_VIEWS === "tomcat"
const franken = process.env.FLYENV_CAPTURE_VIEWS === "frankenphp"
const nginxWindow = process.env.FLYENV_CAPTURE_VIEWS === "nginx-window"
const caddy = process.env.FLYENV_CAPTURE_VIEWS === "caddy"
const apache = process.env.FLYENV_CAPTURE_VIEWS === "apache"
const consulSources = process.env.FLYENV_CAPTURE_VIEWS === "consul-sources"
const etcdSources = process.env.FLYENV_CAPTURE_VIEWS === "etcd-sources"
const etcd = process.env.FLYENV_CAPTURE_VIEWS === "etcd"
const consul = process.env.FLYENV_CAPTURE_VIEWS === "consul"
const rnacos = process.env.FLYENV_CAPTURE_VIEWS === "rnacos"
const qdrant = process.env.FLYENV_CAPTURE_VIEWS === "qdrant"
const languagePair = process.env.FLYENV_CAPTURE_VIEWS === "bun-deno"
const serviceFixture = languagePair || tomcat || franken || nginxWindow || caddy || apache || etcd || consul || rnacos || qdrant
const versionPage = nginxWindow ? "Nginx" : caddy ? "Caddy" : apache ? "Apache" : qdrant ? "Qdrant" : rnacos ? "Rnacos" : consulSources ? "Consul" : null
const postgresql = process.env.FLYENV_CAPTURE_VIEWS === "postgresql"
const startup = process.env.FLYENV_CAPTURE_VIEWS === "startup-group"
const about = process.env.FLYENV_CAPTURE_VIEWS === "about"
const helper = process.env.FLYENV_CAPTURE_VIEWS === "helper"
const general = process.env.FLYENV_CAPTURE_VIEWS === "settings-base"
const settingsUI = process.env.FLYENV_CAPTURE_VIEWS === "settings-ui"
const settings = process.env.FLYENV_CAPTURE_VIEWS === "settings"
const projects = process.env.FLYENV_CAPTURE_VIEWS === "node-projects"
const projectViews = {
  name: "project-fixture-boundaries",
  enforce: "pre",
  resolveId(id, importer) {
    const page = importer?.split("?")[0]
    if (languagePair && page?.endsWith("/LanguageProjects/sort.vue") && id === "./setup") return installedAdapters
    if (page?.endsWith("/LanguageProjects/index.vue")) {
      if (id === "./setup") return languagePair ? installedAdapters : resolve("project-adapters.mjs")
      if (!languagePair && (id === "./config.vue" || id === "./sort.vue")) return "\0unused-project-page"
    }
    if (page?.endsWith("/Nodejs/projects/index.vue") && id === "./package.vue") return "\0unused-project-page"
  },
  load(id) {
    if (id === "\0unused-project-page") return "export default {}"
  },
}
const unusedSetupViews = {
  name: "exclude-unmounted-settings-pages",
  enforce: "pre",
  resolveId(id, importer) {
    const otherTab = importer?.split("?")[0].endsWith("/Setup/Index.vue") && /^\.\/(?:Common\.vue|(?:UIConfig|Licenses|About|Plugins)\/index\.vue)$/.test(id)
    if (general) {
      const owner = importer?.split("?")[0] || ""
      if (owner.endsWith("/Setup/Index.vue") && id.startsWith("./") && id !== "./Common.vue") return "\0unused-settings-page"
      if (owner.endsWith("/AI/index.vue") && id === "./Chat/index.vue") return "\0unused-settings-page"
      if (owner.includes("/Setup/WindowsElevationMethod/") && id === "./Controller") return resolve("settings-base-adapters.mjs")
      return
    }
    if (helper) {
      const owner = importer?.split("?")[0] || ""
      if (owner.endsWith("/util/XTerm.ts") && id === "./IPC") return resolve("helper-adapters.mjs")
      if (owner.endsWith("/Setup/Common/Windows.vue") && id.includes("/AutoLanch/")) return
      if (owner.includes("/Setup/WindowsElevationMethod/") && id === "./Controller") return resolve("helper-adapters.mjs")
      if ((owner.endsWith("/Setup/Index.vue") && id.startsWith("./") && id !== "./Common.vue") ||
          (owner.endsWith("/Setup/Common.vue") && id.startsWith("./") && !id.startsWith("./Common/")) ||
          (owner.includes("/Setup/Common/") && id.startsWith("../") && !/FlyEnvHelper|WindowsElevationMethod|AutoStartService/.test(id))) return "\0unused-settings-page"
      return
    }
    if (settingsUI) {
      if (importer?.split("?")[0].endsWith("/Setup/Index.vue") && id !== "./UIConfig/index.vue" && id.startsWith("./"))
        return "\0unused-settings-page"
      return
    }
    if (about) {
      const inactiveTab = importer?.split("?")[0].endsWith("/Setup/Index.vue") && /^\.\/(?:Common\.vue|(?:UIConfig|Licenses|Module|Plugins)\/index\.vue)$/.test(id)
      if (inactiveTab || id.endsWith("/components/Feedback/index.vue")) return "\0unused-settings-page"
      return
    }
    if (otherTab || id === "./module/moduleAdd.vue") return "\0unused-settings-page"
  },
  load(id) {
    if (id === "\0unused-settings-page") return "export default {}"
  },
}
await build({
  configFile: false,
  base: "./",
  plugins: [(versionPage || languagePair) && {
    name: "service-version-snapshots", enforce: "pre",
    resolveId(id, from = "") {
      if ((consulSources && from.includes("/Consul/Index.vue") && ["./Config.vue", "./Logs.vue", "../ServiceManager/index.vue"].includes(id))
          || (from.includes("/VersionManager/index.vue") && id === "./sdkman/index.vue")
          || (from.includes("/VersionManager/brew/index.vue") && id === "./PackageTerminal.vue"))
        return "\0unmounted-version-tab"
      if ((from.includes("/VersionManager/setup.ts") && id === "./brew/Controller")
          || (from.includes("/VersionManager/brew/") && id === "./Controller")
          || (from.includes("/ServiceManager/delDialog.vue") && id === "./VersionDeleteController"))
        return installedAdapters
    },
    load(id) { if (id === "\0unmounted-version-tab") return "export default {}" },
  }, etcdSources && {
    name: "etcd-static-boundaries", enforce: "pre",
    resolveId(id, from = "") {
      if ((from.includes("/Etcd/Index.vue") && ["./Config.vue", "./Logs.vue", "../ServiceManager/index.vue"].includes(id))
          || (from.includes("/VersionManager/index.vue") && ["./brew/index.vue", "./port/index.vue", "./sdkman/index.vue"].includes(id)))
        return "\0etcd-closed-tab"
      if ((from.includes("/VersionManager/setup.ts") && id === "./brew/Controller")
          || (from.includes("/ServiceManager/delDialog.vue") && id === "./VersionDeleteController"))
        return installedAdapters
    },
    load(id) { if (id === "\0etcd-closed-tab") return "export default {}" },
  }, tools && {
    name: "tools-closed-custom-form", enforce: "pre",
    resolveId(id,from="") {
      if (windowsEnv && from.includes("/Tools/SystenEnv/") && (id === "./Index.vue" || id.startsWith("monaco-editor/"))) return "\0closed-custom-tool"
      if (portKill && from.includes("/Tools/PortKill/Index.vue") && id === "./Controller") return resolve("port-kill-adapters.mjs")
      if (id === "./add.vue" && from.includes("/Tools/Index.vue")) return "\0closed-custom-tool"},
    load(id) {if (id === "\0closed-custom-tool") return "export default {}"},
  }, installedFixture && {
    name:"installed-service-readonly-state",enforce:"pre",
    resolveId(id,importer){
      const from=importer ?? ""
      if ((from.includes("/ServiceManager/index.vue") && id==="./setup") || (from.includes("/ServiceManager/EXT/index.vue") && id==="./store"))
        return installedAdapters
      if (elasticsearch && from.includes("/Elasticsearch/Index.vue") && id === "../VersionManager/index.vue") return "\0closed-service-tab"
      if (mailpit && from.includes("/MailPit/Index.vue") && ["./Config.vue", "./Logs.vue", "../VersionManager/index.vue"].includes(id)) return "\0closed-service-tab"
      if (minio) {
        if (from.includes("/Minio/Index.vue") && id === "./setup") return installedAdapters
        if (from.includes("/VersionManager/index.vue") && ["./brew/index.vue", "./port/index.vue", "./sdkman/index.vue"].includes(id)) return "\0closed-service-tab"
        if ((from.includes("/VersionManager/setup.ts") && id === "./brew/Controller")
            || (from.includes("/ServiceManager/delDialog.vue") && id === "./VersionDeleteController")) return installedAdapters
      }
      if(from.includes("/Memcached/Index.vue") && id==="../VersionManager/index.vue")return "\0closed-service-tab"
    },
    load(id){if(id==="\0closed-service-tab")return "export default {}"},
  }, mysqlFamily && {
    name: "mysql-family-fixture-boundaries", enforce: "pre",
    resolveId(id, from = "") {
      if ((from.includes("/ServiceManager/index.vue") && id === "./setup") ||
          (from.includes("/ServiceManager/EXT/index.vue") && id === "./store") ||
          (from.includes("/Mysql/Index.vue") && id === "./mysql")) return resolve("mysql-family-adapters.mjs")
      if ((from.includes("/Mysql/Index.vue") || from.includes("/MariaDB/Index.vue")) &&
          (id === "../VersionManager/index.vue" || id === "./Group/Index.vue" || id.endsWith("/Manage/index.vue")))
        return "\0closed-sql-page"
    },
    load(id) { if (id === "\0closed-sql-page") return "export default {}" },
  },
  apacheHosts && {
    name: "host-site-readonly-boundaries", enforce: "pre",
    resolveId(id, importer = "") {
      if (!importer.includes("/components/Host/")) return
      if (importer.includes("/Host/Tomcat/") && ["./TomcatSiteController", "./RewriteEditor.vue"].includes(id))
        return "\0closed-host-site-component"
      if (importer.includes("/Host/VhostTmpl/") && id === "./edit.vue") return "\0closed-host-site-component"
      if (["./store", "./HostsSettingsController"].includes(id)) return resolve("apache-hosts-adapters.mjs")
      if (["./Logs.vue", "./Vhost.vue", "./Link.vue", "./Hosts.vue", "./Tomcat/Edit.vue", "./Tomcat/ListTable.vue",
           "./CreateProject/new.vue", "./Sort/index.vue"].includes(id)) return "\0closed-host-site-component"
    },
    load(id) { if (id === "\0closed-host-site-component") return "export default {}" },
  },
  serviceFixture && {
    name: "apache-installed-fixture", enforce: "pre",
    resolveId(id, from = "") {
      if ((from.includes("/ServiceManager/index.vue") && id === "./setup") ||
          (from.includes("/ServiceManager/EXT/index.vue") && id === "./store"))
        return resolve("service-adapters.mjs")
      if (tomcat && from.includes("/Tomcat/Index.vue") &&
          ["./Config.vue", "./Logs.vue", "../VersionManager/index.vue"].includes(id))
        return "\0service-closed-versions"
      if ((from.includes("/FrankenPHP/Index.vue") || from.includes("/Etcd/Index.vue") || from.includes("/Consul/Index.vue")) && id === "../VersionManager/index.vue")
        return "\0service-closed-versions"
    },
    load(id) {
      if (id === "\0service-closed-versions") return "export default {}"
    },
  }, postgresql && {
    name: "postgresql-fixture-boundaries", enforce: "pre",
    resolveId(id, from = "") {
      if ((from.includes("/ServiceManager/index.vue") && id === "./setup") ||
          (from.includes("/ServiceManager/EXT/index.vue") && id === "./store") ||
          (from.includes("/PostgreSql/Index.vue") && id === "./setup"))
        return resolve("postgresql-adapters.mjs")
      if (from.includes("/PostgreSql/Index.vue") && id === "./PgAdminPanel")
        return "\0closed-pgadmin"
      if (from.includes("/PostgreSql/Index.vue") && id === "../VersionManager/index.vue")
        return "\0unmounted-postgresql-page"
    },
    load(id) {
      if (id === "\0closed-pgadmin") return "export default {opening:false}"
      if (id === "\0unmounted-postgresql-page") return "export default {}"
    },
  }, startup && {
    name:"startup-group-fixture-boundaries", enforce:"pre",
    resolveId(id, importer) {
      if (importer?.includes("/StartupGroup/GroupEditor.vue") && id === "./class/StartupGroupManager") return resolve("startup-adapters.mjs")
    },
  }, (projects || languagePair) && projectViews, (settings || about || settingsUI || general || helper) && unusedSetupViews, vue(), jsx()],
  resolve: {
    alias: [
      ...(languagePair ? [
        {find: "@proof/service-profiles", replacement: resolve("bun-deno-profiles.mjs")},
        {find: /^@\/(?:util\/Project|components\/(?:LanguageProjects\/ProjectItem|ServiceManager\/setup|Setup\/store)|router)$/, replacement: installedAdapters},
      ] : []),
      ...(versionPage || languagePair ? [
        {find: "@proof/service-page", replacement: resolve(languagePair ? "bun-deno-page.mjs" : "src/render/components/" + versionPage + "/Index.vue")},
        {find: "@/util/Version", replacement: resolve("src/render/util/Version.ts")},
        {find: /^(?:@lang\/index|@\/(?:store\/(?:app|brew)|core\/(?:Module|VueExtend)|util\/(?:InstalledVersionNote|NodeFn|XTerm)|components\/VersionManager\/sdkman\/setup))$/, replacement: installedAdapters},
      ] : []),
      ...(etcdSources ? [
        {find: "@proof/service-page", replacement: resolve("src/render/components/Etcd/Index.vue")},
        {find: "@/util/Version", replacement: resolve("src/render/util/Version.ts")},
        {find: /^@\/(?:store\/brew|core\/(?:Module|VueExtend)|util\/InstalledVersionNote|components\/VersionManager\/(?:brew|port|sdkman)\/setup)$/, replacement: installedAdapters},
      ] : []),
      ...(tools ? [{
        find: /^@\/(?:core\/(?:AppTool|Base)|util\/(?:Index|AsyncComponent|Element))$/,
        replacement: resolve(portKill ? "port-kill-adapters.mjs" : windowsEnv ? "windows-env-adapters.mjs" : "tools-adapters.mjs"),
      }] : []),
      ...(windowsEnv ? [{
        find: /^@\/util\/(?:NodeFn|IPC|File)$/, replacement: resolve("windows-env-adapters.mjs"),
      }] : []),
      ...(portKill ? [{
        find: "@/store/searchHistory", replacement: resolve("port-kill-adapters.mjs"),
      }] : []),
      ...(minio ? [
        {find: "@proof/service-page", replacement: resolve("src/render/components/Minio/Index.vue")},
        {find: "@/util/Version", replacement: resolve("src/render/util/Version.ts")},
        {find: /^@\/(?:util\/(?:File|NodeFn|InstalledVersionNote)|core\/VueExtend|components\/VersionManager\/(?:brew|port|sdkman)\/setup)$/, replacement: installedAdapters},
      ] : []),
      ...(installedFixture ? [{
        find:/^(?:@lang\/index|@\/(?:store\/(?:app|brew)|core\/Module|components\/ServiceManager\/(?:EXT\/store|Pgsql\/extension.vue)))$/,
        replacement:installedAdapters,
      }] : []),
      ...(mysqlFamily ? [{
        find: /^@\/components\/(?:ServiceManager\/Pgsql\/extension|Mysql\/Manage\/index)\.vue$/,
        replacement: resolve("mysql-family-adapters.mjs"),
      }, {
        find: /^(?:@lang\/index|@\/(?:store\/(?:app|brew)|core\/Module|components\/(?:ServiceManager\/EXT\/store|Mysql\/Manage\/manage)|util\/AsyncComponent))$/,
        replacement: resolve("mysql-family-adapters.mjs"),
      }] : []),
      ...(apache || nginxWindow || caddy || tomcat || franken ? [{find: "@/core/ASide", replacement: resolve("service-adapters.mjs")}] : []),
      ...(vhosts ? [{ find: /^@\/util\/Editor$/, replacement: resolve("src/render/util/Editor.ts") }] : []),
      ...(apacheHosts ? [{
        find: /^(?:@lang\/index|@\/(?:store\/(?:app|brew)|core\/(?:Base|DataDirectoryStartup|VueExtend)|util\/(?:Host|Index|Element|Editor|Project|NodeFn|Service|IPC)|components\/Host\/Edit\/rewrite|router(?:\/index)?|components\/(?:Setup|Host)\/store))$/,
        replacement: resolve("apache-hosts-adapters.mjs"),
      }] : []),
      ...(franken ? [{
        find: /^(?:@\/util\/AsyncComponent|@\/components\/PHP\/Config\.vue)$/,
        replacement: resolve("service-adapters.mjs"),
      }] : []),
      ...(consul ? [{find: "@/util/NodeFn", replacement: resolve("consul-node.mjs")}] : []),
      ...(serviceFixture ? [{find: "@proof/service-page", replacement: resolve("src/render/components/" + (consul ? "Consul" : etcd ? "Etcd" : tomcat ? "Tomcat" : franken ? "FrankenPHP" : "Apache") + "/Index.vue")},
      {find: "@proof/service-profiles", replacement: resolve(process.env.FLYENV_CAPTURE_VIEWS + "-profiles.json")}, {
        find: /^(?:@lang\/index|@\/(?:store\/(?:app|brew)|core\/Module|components\/ServiceManager\/(?:EXT\/store|Pgsql\/extension.vue)))$/,
        replacement: resolve("service-adapters.mjs"),
      }] : []),
      ...(postgresql ? [{
        find: /^(?:@lang\/index|@\/(?:store\/(?:app|brew)|core\/Module|util\/File|components\/(?:ServiceManager\/EXT\/store|PostgreSql\/setup)))$/,
        replacement: resolve("postgresql-adapters.mjs"),
      }, {
        find: "@/components/ServiceManager/Pgsql/extension.vue",
        replacement: resolve("postgresql-adapters.mjs"),
      }] : []),
      ...(process.env.FLYENV_CAPTURE_VIEWS === "app-log" ? [{
        find: /^(?:@\/util\/(?:NodeFn|IPC)|@lang\/index|@\/core\/VueExtend)$/,
        replacement: resolve("app-log-adapters.mjs"),
      }] : []),
      ...(startup ? [{
        find: /^(?:@lang\/index|@\/util\/Element|@\/core\/type)$/,
        replacement: resolve("startup-adapters.mjs"),
      }] : []),
      ...(projects ? [{
        find: /^(?:@\/(?:util\/(?:NodeFn|Element|AsyncComponent|Project)|components\/(?:Setup\/store|LanguageProjects\/ProjectItem)|router|store\/(?:app|brew))|@lang\/index)$/,
        replacement: resolve("project-adapters.mjs"),
      }] : []),
      ...(about ? [{
        find: /^(?:@lang\/index|@\/(?:components\/Setup\/store|store\/app|util\/(?:AsyncComponent|IPC|NodeFn)))$/,
        replacement: resolve("about-adapters.mjs"),
      }] : []),
      ...(process.env.FLYENV_CAPTURE_VIEWS === "manual-hosts" ? [{
        find: /^(?:@lang\/index|@\/(?:store\/app|util\/(?:IPC|Index|NodeFn(?:\.js)?)|core\/VueExtend))$/,
        replacement: resolve("manual-hosts-adapters.mjs"),
      }] : []),
      ...(general ? [
        {find: /^(?:@lang\/index|@\/(?:components\/(?:Setup\/store|AI\/(?:setup|store)|Tools\/store|FlyEnvHelper\/setup)|store\/(?:app|brew|helper)|util\/(?:IPC|Index|Element|NodeFn|XTerm)|core\/LanguageService))$/, replacement: resolve("settings-base-adapters.mjs")},
        {find: "@lang", replacement: resolve("src/lang")},
      ] : []),
      ...(helper ? [{
        find: /^(?:@lang\/index|@\/(?:components\/Setup\/store|store\/(?:app|helper)|util\/(?:IPC|Index|Element|NodeFn|Host)|core\/VueExtend))$/,
        replacement: resolve("helper-adapters.mjs"),
      }] : []),
      ...(settingsUI ? [{
        find: /^(?:@lang\/index|@\/(?:components\/Setup\/store|store\/app|util\/NodeFn))$/,
        replacement: resolve("settings-ui-adapters.mjs"),
      }] : []),
      ...(settings ? [{
        find: /^(?:@\/(?:util\/(?:NodeFn|Element|AsyncComponent|Index)|core\/(?:Module|ModuleCustomer|App|Base)|components\/Setup\/store|router|store\/app)|@lang\/index)$/,
        replacement: resolve("settings-adapters.mjs"),
      }] : []),
      {
        find: /^(?:@\/util\/(?:NodeFn|IPC|Version)|@\/store\/(?:app|brew)|@lang\/index)$/,
        replacement: resolve("fixture-adapters.mjs"),
      },
      { find: "@shared", replacement: resolve("src/shared") },
      { find: "@", replacement: resolve("src/render") },
    ],
  },
  build: { outDir: "capture-build", target: "esnext", minify: false },
})
