import { dirname, join, normalize } from "path"
import { categories, recipes, type Environment, type ModuleName } from "./Catalog"
import { apacheVhost, caddyConfig, nginxVhost } from "./Web"

export type Base = { name: string; dir: string; flag: string; comment: string; mirror: string }
type FileIntent = { path: string; content: string; kind: string }
export type BuildRequest = Base & { json: string; files: FileIntent[] }
export type BuilderApi = {
  tags(): Record<string, string[]>
  mirrors(): string[]
  zone(): string
  choose(kind: "compose" | "directory"): Promise<string | null>
  subdirs(root: string): Promise<string[]>
  preview(json: string): Promise<string>
  save(data: BuildRequest): Promise<void | false>
}

export type Form = {
  version: string
  wwwRoot: string
  docRoot: string
  localPorts: string[]
  environment: Environment
  command: string
  persistence: boolean
}
export type Forms = Record<ModuleName, Form>

export function createForms(): Forms {
  const forms = {} as Forms
  for (const name of Object.values(categories).flat()) {
    const r = recipes[name]
    forms[name] = {
      version: "latest",
      wwwRoot: "",
      docRoot: "/",
      localPorts: r.ports.map((port) => (port === "80" ? "8080" : port)),
      environment: { ...r.environment },
      command: r.command ?? "",
      persistence: r.persistence ?? false,
    }
  }
  return forms
}

export function validate(
  base: Base,
  selected: ModuleName[],
  forms: Forms,
  label: (key: string) => string,
) {
  const required = (key: string) => label(key) + label("podman.require")
  if (!selected.length) return label("podman.ModuleEmpty")
  if (!base.name) return required("common.label.name")
  if (!base.dir) return required("podman.ComposeFileSaveDir")
  if (!/^[a-z0-9][a-z0-9_-]*$/.test(base.flag)) return label("podman.ComposeNameErrorTips")
  for (const name of selected) {
    const form = forms[name]
    if ((recipes[name].docRoot || name === "Apache Tomcat") && !form.wwwRoot)
      return required("host.placeholderRootPath")
    if ((name === "MariaDB" || name === "MySQL") && !form.environment.MYSQL_ROOT_PASSWORD)
      return required("mysql.rootPassword")
  }
  return ""
}

function mirrorHost(value: string) {
  const mirror = value.trim()
  if (!mirror) return ""
  const url = new URL(/^https?:\/\//i.test(mirror) ? mirror : "https://" + mirror)
  return url.host + "/"
}

const web = ["Apache HTTP Server", "Nginx", "Caddy"] as const
const network = "flyenv-network"
const folder = "flyenv-docker-compose"
type Bind = { type: "bind"; source: string; target: string; read_only?: boolean }

// No filesystem effects. A preview includes just one service while still using
// the selected PHP/web pair to resolve its container mounts.
export function generate(
  base: Base,
  selected: ModuleName[],
  forms: Forms,
  zone: string,
  chinese: boolean,
  preview?: ModuleName,
): BuildRequest {
  const mirror = mirrorHost(base.mirror)
  const services: Record<string, unknown> = {}
  const files: FileIntent[] = []
  function file(kind: string, path: string, content = "") {
    if (!preview) files.push({ kind, path, content })
  }
  const phpPort = selected.includes("PHP") ? recipes.PHP.ports[0] : undefined
  for (const name of preview ? [preview] : selected) {
    const r = recipes[name]
    const form = forms[name]
    const image = mirror + r.image + ":" + form.version + (name === "PHP" ? "-fpm" : "")
    const ports = r.ports.map(
      (port, i) =>
        form.localPorts[i] + ":" + port + (name === "Consul" && port === "8600" ? "/udp" : ""),
    )
    const service: Record<string, unknown> = { image, ports }
    const environment: Environment = { TZ: zone, ...form.environment }
    if (!chinese && name === "Go (Golang)") environment.GOPROXY = ""
    if (!chinese && name === "Rust") {
      environment.RUSTUP_DIST_SERVER = ""
      environment.RUSTUP_UPDATE_ROOT = ""
    }
    const volumes: Bind[] = []
    function bind(source: string, target: string, read_only = false) {
      volumes.push({ type: "bind", source, target, read_only })
    }
    if (name !== "PHP" && !r.docRoot && name !== "Apache Tomcat") service.environment = environment
    service.networks = [network]
    if (r.command !== undefined) {
      service.working_dir = "/app"
      service.command = form.command
      if (r.cache) {
        const [dir, target] = r.cache
        file("mkdir", dir)
        bind(join(dirname(base.dir), folder, dir), target)
      }
    }
    if (name === "Consul") service.command = "agent -ui -client=0.0.0.0"
    if (name === "etcd") service.command = ["etcd"]
    if (name === "Elasticsearch") service.ulimits = { memlock: { soft: -1, hard: -1 } }
    if (form.persistence && r.data) {
      const dir = name.toLowerCase() + "/data"
      file("mkdir", dir)
      volumes.push({ type: "bind", source: "./" + folder + "/" + dir, target: r.data })
    }
    if (name === "PHP") {
      const server = web.find((key) => selected.includes(key))
      if (server) bind(normalize(forms[server].wwwRoot), recipes[server].root!)
    }
    const wwwRoot = name === "PHP" ? form.wwwRoot.trim() : form.wwwRoot
    if (r.root && (wwwRoot || r.docRoot || name === "Apache Tomcat")) bind(normalize(wwwRoot || "."), r.root)
    if (name === "Caddy") {
      const path = "caddy/config/Caddyfile"
      file("mkdir", "caddy/config")
      file("write", path, caddyConfig(form.docRoot, phpPort))
      bind("./" + folder + "/" + path, "/etc/caddy/Caddyfile")
    }
    if (name === "Apache HTTP Server" || name === "Nginx") {
      const apache = name === "Apache HTTP Server"
      const dir = r.service + "/conf"
      const conf = dir + (apache ? "/httpd.conf" : "/nginx.conf")
      file("mkdir", dir)
      file(r.service, conf)
      if (apache) bind("./" + folder + "/" + conf, "/usr/local/apache2/conf/httpd.conf")
      if (phpPort) {
        const root = form.docRoot === "/" ? r.root! : join(r.root!, form.docRoot)
        const path = dir + "/vhost.conf"
        file("write", path, apache ? apacheVhost(root, phpPort) : nginxVhost(root, phpPort))
        bind(
          "./" + folder + "/" + path,
          apache ? "/usr/local/apache2/conf/extra/vhost.conf" : "/etc/nginx/conf.d/default.conf",
          true,
        )
      }
    }
    if (volumes.length || name === "Java") service.volumes = volumes
    if (r.docRoot || name === "Apache Tomcat") service.environment = environment
    services[r.service] = service
  }
  const json = JSON.stringify(
    preview ? { services } : { services, networks: { [network]: { driver: "bridge" } } },
  )
  return { ...base, mirror: base.mirror.trim(), json, files }
}
