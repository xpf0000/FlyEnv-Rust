// Podman/compose/composeBuild.vue and compose-build/Form at c39c72d.
// Only forms listed in the source category picker are selectable.
export const categories = {
  webServer: ["Apache HTTP Server", "Caddy", "Consul", "Nginx", "Apache Tomcat"],
  language: [
    "Bun",
    "Deno",
    "Erlang",
    "Go (Golang)",
    "Java",
    "Node.js",
    "PHP",
    "Python",
    "Ruby",
    "Rust",
  ],
  dataBaseServer: ["MariaDB", "MongoDB", "MySQL", "PostgreSQL"],
  cacheAndQueue: ["Memcached", "RabbitMQ", "Redis"],
  serviceGovernance: ["etcd"],
  emailServer: ["Mailpit"],
  searchEngine: ["Elasticsearch", "Meilisearch"],
} as const

export type ModuleName = (typeof categories)[keyof typeof categories][number]
export type Environment = Record<string, string | number>
type Recipe = {
  service: string
  image: string
  ports: string[]
  environment?: Environment
  command?: string
  cache?: [string, string]
  root?: string
  docRoot?: boolean
  persistence?: boolean
  data?: string
  fields?: string[]
}

export const recipes: Record<ModuleName, Recipe> = {
  "Apache HTTP Server": {
    service: "apache",
    image: "httpd",
    ports: ["80"],
    root: "/usr/local/apache2/htdocs",
    docRoot: true,
  },
  Caddy: { service: "caddy", image: "caddy", ports: ["80"], root: "/srv", docRoot: true },
  Consul: {
    service: "consul",
    image: "consul",
    ports: ["8500", "8600"],
    environment: {
      CONSUL_LOCAL_CONFIG: '{"datacenter": "dc1", "server": true, "bootstrap_expect": 1}',
      CONSUL_BIND_INTERFACE: "eth0",
      CONSUL_CLIENT_INTERFACE: "eth0",
    },
    persistence: false,
    data: "/consul/data",
  },
  Nginx: {
    service: "nginx",
    image: "nginx",
    ports: ["80"],
    root: "/usr/share/nginx/html",
    docRoot: true,
  },
  "Apache Tomcat": {
    service: "tomcat",
    image: "tomcat",
    ports: ["8080"],
    environment: { CATALINA_OPTS: "-Xms512m -Xmx1024m" },
    root: "/usr/local/tomcat/webapps/ROOT",
  },
  Bun: {
    service: "bun",
    image: "oven/bun",
    ports: ["3000"],
    environment: { NODE_ENV: "development", NPM_CONFIG_CACHE: "/app/.npm" },
    command: 'sh -c "bun install && bun run start"',
    root: "/app",
  },
  Deno: {
    service: "deno",
    image: "denoland/deno",
    ports: ["3000"],
    environment: { DENO_ENV: "development", NPM_CONFIG_CACHE: "/app/.npm", DENO_DIR: "/app" },
    command:
      'sh -c "deno install && deno run --allow-net --allow-read --allow-write --allow-env main.ts"',
    root: "/app",
  },
  Erlang: {
    service: "erlang",
    image: "erlang",
    ports: ["8080"],
    environment: {
      ERLANG_HOME: "/usr/local/lib/erlang",
      LANG: "en_US.UTF-8",
      ERL_AFLAGS: "-kernel shell_history enabled",
    },
    command: 'sh -c "rebar3 compile && rebar3 shell"',
    root: "/app",
  },
  "Go (Golang)": {
    service: "go",
    image: "golang",
    ports: ["8080"],
    environment: { CGO_ENABLED: "0", GOPROXY: "https://goproxy.cn,direct", GOCACHE: "/go/pkg/cache" },
    command: "",
    root: "/app",
    cache: ["go/cache", "/go/pkg/cache"],
  },
  Java: {
    service: "Java",
    image: "openjdk",
    ports: ["8080"],
    environment: { JAVA_OPTS: "-Xms512m -Xmx1024m" },
    command: "",
    root: "/app",
  },
  "Node.js": {
    service: "node",
    image: "node",
    ports: ["3000"],
    environment: { NODE_ENV: "development", NPM_CONFIG_CACHE: "/app/.npm" },
    command: 'sh -c "npm install && npm start"',
    root: "/app",
  },
  PHP: { service: "php", image: "php", ports: ["9000"], root: "/var/www/html" },
  Python: {
    service: "python",
    image: "python",
    ports: ["8000"],
    environment: { PYTHONDONTWRITEBYTECODE: "1", PIP_CACHE_DIR: "/root/.pip/cache" },
    command: 'sh -c "pip install -r requirements.txt && python app.py"',
    root: "/app",
    cache: ["python/pip_cache", "/root/.pip/cache"],
  },
  Ruby: {
    service: "ruby",
    image: "ruby",
    ports: ["3000"],
    environment: { BUNDLE_PATH: "/usr/local/bundle", BUNDLE_FORCE_RUBY_PLATFORM: "1" },
    command: 'sh -c "bundle install && bundle exec rails server -b 0.0.0.0"',
    root: "/app",
    cache: ["ruby/gems_bundle", "/usr/local/bundle"],
  },
  Rust: {
    service: "rust",
    image: "rust",
    ports: ["8080"],
    environment: {
      CARGO_HOME: "/root/.cargo",
      RUSTUP_DIST_SERVER: "https://mirrors.ustc.edu.cn/rust-static",
      RUSTUP_UPDATE_ROOT: "https://mirrors.ustc.edu.cn/rust-static/rustup",
    },
    command: 'sh -c "cargo build --release && /app/target/release/$(basename $PWD)"',
    root: "/app",
    cache: ["rust/cargo_home", "/root/.cargo"],
  },
  MariaDB: {
    service: "mariadb",
    image: "mariadb",
    ports: ["3306"],
    environment: {
      MYSQL_ROOT_PASSWORD: "root",
      MYSQL_DATABASE: "",
      MYSQL_USER: "",
      MYSQL_PASSWORD: "",
    },
    persistence: false,
    data: "/var/lib/mysql",
    fields: ["MYSQL_ROOT_PASSWORD", "MYSQL_DATABASE", "MYSQL_USER", "MYSQL_PASSWORD"],
  },
  MongoDB: {
    service: "mongodb",
    image: "mongo",
    ports: ["27017"],
    environment: {
      MONGO_INITDB_ROOT_USERNAME: "admin",
      MONGO_INITDB_ROOT_PASSWORD: "admin_password",
      MONGO_INITDB_DATABASE: "mydatabase",
    },
    persistence: false,
    data: "/data/db",
    fields: ["MONGO_INITDB_ROOT_USERNAME", "MONGO_INITDB_ROOT_PASSWORD", "MONGO_INITDB_DATABASE"],
  },
  MySQL: {
    service: "mysql",
    image: "mysql",
    ports: ["3306"],
    environment: {
      MYSQL_ROOT_PASSWORD: "root",
      MYSQL_DATABASE: "",
      MYSQL_USER: "",
      MYSQL_PASSWORD: "",
    },
    persistence: false,
    data: "/var/lib/mysql",
    fields: ["MYSQL_ROOT_PASSWORD", "MYSQL_DATABASE", "MYSQL_USER", "MYSQL_PASSWORD"],
  },
  PostgreSQL: {
    service: "postgres",
    image: "postgres",
    ports: ["5432"],
    environment: {
      POSTGRES_USER: "postgres",
      POSTGRES_PASSWORD: "postgres",
      POSTGRES_DB: "mydatabase",
    },
    persistence: false,
    data: "/var/lib/postgresql/data",
    fields: ["POSTGRES_USER", "POSTGRES_PASSWORD", "POSTGRES_DB"],
  },
  Memcached: { service: "memcached", image: "memcached", ports: ["11211"] },
  RabbitMQ: {
    service: "rabbitmq",
    image: "rabbitmq",
    ports: ["5672", "15672"],
    environment: { RABBITMQ_DEFAULT_USER: "guest", RABBITMQ_DEFAULT_PASS: "guest" },
    persistence: true,
    data: "/var/lib/rabbitmq",
    fields: ["RABBITMQ_DEFAULT_USER", "RABBITMQ_DEFAULT_PASS"],
  },
  Redis: {
    service: "redis",
    image: "redis",
    ports: ["6379"],
    environment: { REDIS_PASSWORD: "" },
    persistence: false,
    data: "/data",
    fields: ["REDIS_PASSWORD"],
  },
  etcd: {
    service: "etcd",
    image: "quay.io/coreos/etcd",
    ports: ["2379"],
    environment: {
      ALLOW_NONE_AUTHENTICATION: "yes",
      ETCD_LISTEN_CLIENT_URLS: "http://0.0.0.0:2379",
      ETCD_ADVERTISE_CLIENT_URLS: "http://0.0.0.0:2379",
    },
    persistence: false,
    data: "/var/lib/etcd",
  },
  Mailpit: {
    service: "mailpit",
    image: "axllent/mailpit",
    ports: ["1025", "8025"],
    environment: { MP_MAX_MESSAGES: 500 },
  },
  Elasticsearch: {
    service: "elasticsearch",
    image: "elasticsearch",
    ports: ["9200", "9300"],
    environment: {
      "discovery.type": "single-node",
      ES_JAVA_OPTS: "-Xms512m -Xmx512m",
      "xpack.security.enabled": "false",
    },
    persistence: true,
    data: "/usr/share/elasticsearch/data",
  },
  Meilisearch: {
    service: "meilisearch",
    image: "getmeili/meilisearch",
    ports: ["7700"],
    environment: { MEILI_MASTER_KEY: "meilisearch-master-key" },
    persistence: true,
    data: "/data.ms",
    fields: ["MEILI_MASTER_KEY"],
  },
}
