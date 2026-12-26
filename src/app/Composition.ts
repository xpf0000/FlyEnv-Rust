import { mysqlSite } from "../modules/Hosts/MySQLSite"
import { MysqlCommon } from "../modules/MySQL/Common"
import Manage from "../modules/MySQL/Manage"
import { adminSite } from "../modules/MySQL/AdminSite"
import { market } from "../modules/Setup/Plugins/controller"
import { beginPluginChange, registerPlugins } from "../plugins/Registry"
import { FlyEnv } from "flyenv-native"
import { platform } from "nsh"
import { Application } from "nsh/desktop"
import { AppModules, buildNavigation } from "../core/AppModules"
import { fail } from "../core/Notification"
import { createApacheModule } from "../modules/Apache/Module"
import { createNginxModule } from "../modules/Nginx/Module"
import { createCronModule } from "../modules/Cron/Module"
import { createToolsModule } from "../modules/Tools/Module"
import { createStartupGroups } from "../modules/StartupGroup/Module"
import { resolveInstalledRuntime } from "../components/ServiceManager/Installations"
import { ModuleClient } from "../bridge/ModuleClient"
import { createMongoModule } from "../modules/MongoDB/Module"
import { createRabbitMQModule } from "../modules/RabbitMQ/Module"
import { createElasticsearchModule } from "../modules/Elasticsearch/Module"
import { createMeilisearchModule } from "../modules/MeiliSearch/Module"
import { createConsulModule } from "../modules/Consul/Module"
import { createQdrantModule } from "../modules/Qdrant/Module"
import { createClickHouseModule } from "../modules/ClickHouse/Module"
import { createNeo4jModule } from "../modules/Neo4j/Module"
import { createCliProxyAPIModule } from "../modules/CliProxyAPI/Module"
import { createNumaModule } from "../modules/Numa/Module"
import { createOllamaModule } from "../modules/Ollama/Module"
import { createPureFtpdModule } from "../modules/PureFtpd/Module"
import { createN8nModule } from "../modules/N8N/Module"
import { createHermesModule } from "../modules/Hermes/Module"
import { createMcpModule } from "../modules/MCP/Module"
import { createPodmanModule } from "../modules/Podman/Module"
import { createOpenClawModule } from "../modules/OpenClaw/Module"
import { createAiCliModules } from "../modules/AiCli/Module"
import { createFtpSrvModule } from "../modules/FtpSrv/Module"
import { createTunnelModule } from "../modules/CloudflareTunnel/Module"
import { createCloudflaredModule } from "../modules/Cloudflared/Module"
import { createZincSearchModule } from "../modules/ZincSearch/Module"
import { createRustFSModule } from "../modules/RustFS/Module"
import { createHttpServeModule } from "../modules/HttpServe/Module"
import { createFlutterModule } from "../modules/Flutter/Module"
import { createDnsModule } from "../modules/DNS/Module"
import { createMkCertModule } from "../modules/MkCert/Module"
import { createGitModule } from "../modules/Git/Module"
import { createTemporalModule } from "../modules/Temporal/Module"
import { createTemporalCliModule } from "../modules/TemporalCli/Module"
import { createRnacosModule } from "../modules/Rnacos/Module"
import { createEtcdModule } from "../modules/Etcd/Module"
import { createTypesenseModule } from "../modules/Typesense/Module"
import { createTomcatModule } from "../modules/Tomcat/Module"
import { createMinioModule } from "../modules/Minio/Module"
import { createMailpitModule } from "../modules/Mailpit/Module"
import { createMemcachedModule } from "../modules/Memcached/Module"
import { createSqlModules } from "../modules/MySQLFamily/Module"
import { createFrankenPhpModule } from "../modules/FrankenPHP/Module"
import { createCaddyModule } from "../modules/Caddy/Module"
import { projectCreation } from "../modules/PHP/Create/Page"
import { createTomcatSites, restartForWebSite } from "../modules/Tomcat/Sites"
import { createHostsModule } from "../modules/Hosts/Module"
import { createComposerTab } from "../modules/Composer/Module"
import { createPhpModules } from "../modules/PHP/Module"
import { createPostgresModule } from "../modules/PostgreSQL/Module"
import { createPythonModule, createPythonTemplates } from "../modules/Python/Module"
import { createBunModule } from "../modules/Bun/Module"
import { createDenoModule } from "../modules/Deno/Module"
import { createRubyModule } from "../modules/Ruby/Module"
import { createRustModule } from "../modules/Rust/Module"
import { createDotNetModule } from "../modules/DotNet/Module"
import { createRoadRunnerModule } from "../modules/RoadRunner/Module"
import { projectRuntimes } from "../modules/PHP/ProjectRuntimes"
import { createSwooleCliModule } from "../modules/SwooleCli/Module"
import { createZigModule } from "../modules/Zig/Module"
import { createErlangModule } from "../modules/Erlang/Module"
import { createPerlModule } from "../modules/Perl/Module"
import { createGoModule, createGoTemplates } from "../modules/Go/Module"
import { createJavaModule } from "../modules/Java/Module"
import { createMavenTab } from "../modules/Maven/Module"
import { createGradleModule } from "../modules/Gradle/Module"
import { createSdkmanPage } from "../modules/Sdkman/Module"
import { createNodeModule, createNodeTemplates } from "../modules/Nodejs/Module"
import { createRedisModule } from "../modules/Redis/Module"
import { visibilityStorage } from "../store/ModuleVisibility"
import { createSetupModule } from "../modules/Setup/Module"
import { request, type InstalledList } from "../bridge"
import type { VersionPreferences } from "../core/Module/VersionPreferences"
import { TerminalSessions } from "../components/Terminal/Sessions"
import { t } from "../lang/index"
import { confirm } from "../components/UI/index"
import { createExitHandler, waitForShutdown } from "./Lifecycle"

const osName = platform.os === "macos" ? "macOS" : platform.os === "windows" ? "Windows" : "Linux"
export const sessions: TerminalSessions = new TerminalSessions(() => {
  void request("application.invalidateInstallations").catch(fail).finally(() => {
    for (const module of modules.all()) module.refreshInstalled?.()
  })
})
const startup = createStartupGroups((): AppModules => modules)
export const groupPower = startup.power
const openLicense = () => modules.openSettings("licenses")
const siteVersions = async () => {
  if (platform.os === "windows") return []
  const preferences = await request<VersionPreferences>("phpPreferences.get")
  const [list] = await request<InstalledList[]>("application.installed", {
    mode: "load", targets: [{module: "php", dirs: preferences.dirs}],
  })
  if (list.error) throw new Error(list.error.message)
  return list.items
}
const cron = createCronModule()
const hosts = createHostsModule(siteVersions, {
  cron: (site, items) => cron.openSite(site, items, () => modules.openRelated("cron")),
  runningPhp: () => modules.get("php-fpm")?.service?.runningVersions?.() ?? [],
  installed: engine => {
    const service = modules.get(engine)?.service
    return service && modules.isVisible(engine) ? service.installed?.() : false
  },
  running: engine => !!modules.get(engine)?.service?.running(),
  owner: id => modules.isVisible(id) ? modules.get(id) : undefined,
  reloadTomcat: async revision => {
    const owner = modules.get("tomcat")
    if (!owner?.service || owner.service.disabled()) return
    try { await restartForWebSite(revision) }
    finally { owner.tick?.() }
  },
  refresh: () => {
    for (const engine of ["nginx", "apache", "caddy", "frankenphp"]) modules.get(engine)?.tick?.()
  },
}, platform.os === "macos" ? () => creator : undefined,
  platform.os === "macos" ? () => createTomcatSites(
    async () => { await modules.get("tomcat")?.initialize?.() },
    () => modules.get("tomcat")?.tick?.(),
  ) : undefined, openLicense)
const templates = platform.os === "macos" ? {
  node: createNodeTemplates(), python: createPythonTemplates(), golang: createGoTemplates(),
} : undefined
const creator: ReturnType<typeof projectCreation> = projectCreation(hosts.fromProject, hosts.projectEditor,
  undefined, undefined, templates ? Object.values(templates) : [])

const mcp = createMcpModule(change => {
    const owner = modules.get(change.module)
    if (change.kind === "installed") owner?.refreshInstalled?.()
    else owner?.tick?.()
  })
export const modules: AppModules = new AppModules(
  osName,
  buildNavigation([startup.definition, cron, createToolsModule(), createGitModule(), hosts, createMkCertModule(sessions), createDnsModule(),
    ...createPhpModules(() => modules.activeId(), sessions, openLicense, platform.os === "macos" ?
      (current, php) => createComposerTab(sessions, current, php) : undefined, platform.os === "macos" ? creator : undefined),
    createHttpServeModule({
      choose: () => FlyEnv.chooseHttpServeDirectory(),
      watch: listener => FlyEnv.watchHttpServe(listener),
      openDirectory: path => FlyEnv.openHttpServeDirectory(path),
      saveQr: ({ path, url }) => FlyEnv.saveHttpServeQr(path, url),
    }),
    createApacheModule(sessions), createNginxModule(sessions), createCaddyModule(sessions), createTomcatModule(sessions), createFrankenPhpModule(sessions), createRedisModule(sessions), createNodeModule(sessions, openLicense, templates?.node), createPythonModule(sessions, openLicense, templates?.python), createGoModule(sessions, openLicense, templates?.golang), createBunModule(openLicense), createDenoModule(sessions, openLicense), createRubyModule(sessions, openLicense), createPerlModule(sessions, openLicense), createErlangModule(sessions, openLicense), createRoadRunnerModule(openLicense, async () => projectRuntimes(await siteVersions())), createSwooleCliModule(openLicense), createZigModule(sessions, openLicense), createFlutterModule(openLicense), createDotNetModule(sessions, openLicense), createRustModule(sessions, openLicense), createGradleModule(sessions, (current, installed) => createSdkmanPage("gradle", current, sessions, installed)), createJavaModule((refreshJava, current) => {
    if (platform.os === "windows") return createMavenTab(sessions, current)
    const java = createSdkmanPage("java", current, sessions, refreshJava)
    const maven = createMavenTab(sessions, current, refreshMaven =>
      createSdkmanPage("maven", current, sessions, refreshMaven))
    return {
      ...maven,
      tabs: [{ id: "sdkman", title: () => "SDKMAN", page: java.page }, ...maven.tabs],
      pending: () => java.pending() || maven.pending(),
      dispose: () => { java.dispose(); maven.dispose() },
    }
  }, openLicense), ...createSqlModules(sessions, {
    MysqlCommon, Manage, site: (current, family) => adminSite(mysqlSite(siteVersions, engine => !!modules.get(engine)?.service?.running()), current, family),
  }), createMailpitModule(sessions), createMinioModule(sessions), createMeilisearchModule(), createZincSearchModule(), createCloudflaredModule(sessions), createTunnelModule(), ...createAiCliModules(), createN8nModule(), createHermesModule(), createOpenClawModule(), createPodmanModule(), mcp, createPureFtpdModule(sessions), createFtpSrvModule(), createOllamaModule(sessions), createNumaModule(sessions), createCliProxyAPIModule(sessions), createRustFSModule(), createTypesenseModule(), createConsulModule(sessions), createEtcdModule(sessions), createRnacosModule(sessions), createQdrantModule(), createClickHouseModule(), createNeo4jModule(() => { if (modules.select("java")) sessions.hide() }), createTemporalModule(), createTemporalCliModule(), createElasticsearchModule(), createRabbitMQModule(sessions), createMemcachedModule(), createMongoModule(sessions, current =>
    resolveInstalledRuntime("node", new ModuleClient("node"), current, () => modules.isVisible("node"),
      () => modules.get("node")?.refreshVersionPreferences?.())), createPostgresModule(sessions), createSetupModule(() => modules)]),
  visibilityStorage,
)
modules.reset("nginx")
if (platform.os === "macos") market.observeLocal(report => {
  registerPlugins(modules, report, sessions)
  void mcp.refreshToolCatalog()
}, id => beginPluginChange(modules, id))

export const closeSessions = () => waitForShutdown(() => request("application.shutdown", {}))
export const requestExit = createExitHandler(
  () => modules.all(),
  (dirty) =>
    confirm(t("exit"), dirty ? t("modified") + " · " + t("exitConfirm") : t("exitConfirm")),
  async () => {
    await closeSessions()
    Application.quit()
  },
  fail,
)
