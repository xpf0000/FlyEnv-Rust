import { registerMessages } from "../../lang"

registerMessages("meilisearchFields", {
  db_path: [
    "Designates the location where database files will be created and retrieved",
    "指定数据库文件的创建和检索位置",
  ],
  env: [
    "Configures the instance's environment. Value must be either `production` or `development`.",
    "配置实例环境。值必须为`production`或`development`。",
  ],
  http_addr: [
    "The address on which the HTTP server will listen.",
    "HTTP服务器监听的地址。",
  ],
  master_key: [
    "Sets the instance's master key, automatically protecting all routes except GET /health.",
    "设置实例的主密钥，自动保护除GET /health外的所有路由。",
  ],
  no_analytics: [
    "Deactivates Meilisearch's built-in telemetry when provided.\nMeilisearch automatically collects data from all instances that do not opt out using this flag.\nAll gathered data is used solely for the purpose of improving Meilisearch, and can be deleted at any time.",
    "禁用Meilisearch内置的遥测功能。\nMeilisearch会自动收集未通过此标志选择退出的所有实例的数据。\n所有收集的数据仅用于改进Meilisearch，可随时删除。",
  ],
  http_payload_size_limit: [
    "Sets the maximum size of accepted payloads.",
    "设置接受的有效载荷的最大大小。",
  ],
  log_level: [
    "Defines how much detail should be present in Meilisearch's logs.\nMeilisearch currently supports six log levels, listed in order of increasing verbosity:  `OFF`, `ERROR`, `WARN`, `INFO`, `DEBUG`, `TRACE`",
    "定义Meilisearch日志中应显示的详细程度。\nMeilisearch目前支持六个日志级别，按详细程度递增顺序列出：`OFF`、`ERROR`、`WARN`、`INFO`、`DEBUG`、`TRACE`",
  ],
  max_indexing_memory: [
    "Sets the maximum amount of RAM Meilisearch can use when indexing.",
    "设置索引时Meilisearch可使用的最大RAM量。",
  ],
  max_indexing_threads: [
    "Sets the maximum number of threads Meilisearch can use during indexing.",
    "设置索引期间Meilisearch可使用的最大线程数。",
  ],
  dump_dir: [
    "Sets the directory where Meilisearch will create dump files.",
    "设置Meilisearch创建转储文件的目录。",
  ],
  import_dump: [
    "Imports the dump file located at the specified path. Path must point to a .dump file.",
    "导入位于指定路径的转储文件。路径必须指向.dump文件。",
  ],
  ignore_missing_dump: [
    "Prevents Meilisearch from throwing an error when `import_dump` does not point to a valid dump file.",
    "当`import_dump`未指向有效的转储文件时，防止Meilisearch抛出错误。",
  ],
  ignore_dump_if_db_exists: [
    "Prevents a Meilisearch instance with an existing database from throwing an error when using `import_dump`.",
    "当使用`import_dump`时，防止具有现有数据库的Meilisearch实例抛出错误。",
  ],
  schedule_snapshot: [
    "Enables scheduled snapshots when true, disable when false (the default).\nIf the value is given as an integer, then enables the scheduled snapshot with the passed value as the interval between each snapshot, in seconds.",
    "当为true时启用计划快照，为false时禁用（默认）。\n如果值为整数，则启用计划快照，并将传递的值作为每个快照之间的间隔（秒）。",
  ],
  snapshot_dir: [
    "Sets the directory where Meilisearch will store snapshots.",
    "设置Meilisearch存储快照的目录。",
  ],
  import_snapshot: [
    "Launches Meilisearch after importing a previously-generated snapshot at the given filepath.",
    "在导入给定文件路径的先前生成的快照后启动Meilisearch。",
  ],
  ignore_missing_snapshot: [
    "Prevents a Meilisearch instance from throwing an error when `import_snapshot` does not point to a valid snapshot file.",
    "当`import_snapshot`未指向有效的快照文件时，防止Meilisearch实例抛出错误。",
  ],
  ignore_snapshot_if_db_exists: [
    "Prevents a Meilisearch instance with an existing database from throwing an error when using `import_snapshot`.",
    "当使用`import_snapshot`时，防止具有现有数据库的Meilisearch实例抛出错误。",
  ],
  ssl_cert_path: [
    "Sets the server's SSL certificates.",
    "设置服务器的SSL证书。",
  ],
  ssl_key_path: [
    "Sets the server's SSL key files.",
    "设置服务器的SSL密钥文件。",
  ],
  ssl_auth_path: [
    "Enables client authentication in the specified path.",
    "在指定路径中启用客户端认证。",
  ],
  ssl_ocsp_path: [
    "Sets the server's OCSP file.",
    "设置服务器的OCSP文件。",
  ],
  ssl_require_auth: [
    "Makes SSL authentication mandatory.",
    "使SSL认证成为强制要求。",
  ],
  ssl_resumption: [
    "Activates SSL session resumption.",
    "激活SSL会话恢复。",
  ],
  ssl_tickets: [
    "Activates SSL tickets.",
    "激活SSL票据。",
  ],
  experimental_enable_metrics: [
    "Experimental metrics feature. Enables the Prometheus metrics on the `GET /metrics` endpoint.",
    "实验性指标功能。在`GET /metrics`端点上启用Prometheus指标。",
  ],
  experimental_reduce_indexing_memory_usage: [
    "Experimental RAM reduction during indexing, do not use in production.",
    "实验性减少索引期间的内存使用，请勿在生产环境中使用。",
  ],
  experimental_max_number_of_batched_tasks: [
    "Experimentally reduces the maximum number of tasks that will be processed at once.",
    "实验性减少一次处理的最大任务数量。",
  ],
})
