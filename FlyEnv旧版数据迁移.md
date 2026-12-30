我看了 [FlyEnv 当前主分支源码](https://github.com/xpf0000/FlyEnv/tree/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c)，包括渲染进程、主进程、公共存储封装以及 plugins 目录下的插件。

当前源码版本为 FlyEnv 4.21.2，Electron 39.8.10，localForage 1.10.0。

**看完源码后，我倾向于让 FlyEnv-Rust 直接使用 Rust 读取旧版数据，不强制依赖旧版 Electron 提前导出。**

原因有三个：

- FlyEnv 的 IndexedDB 使用方式非常统一。
- 绝大部分数据都是普通的 JSON 兼容对象。
- 已经有现成的 Rust 库可以解析 Chromium IndexedDB 的底层数据。

不过，实际存储在 IndexedDB 里的重要数据比我预想的多，不能简单地放弃迁移。

---

# 一、FlyEnv 目前的数据存储架构

目前主要有四种存储方式。

| 存储方式 | 主要内容 | Rust 迁移难度 |
|---|---|---|
| `user.json` | 全局设置、服务配置、版本选择等 | 很低 |
| `host.json` | 站点配置 | 很低 |
| localStorage | 界面状态、缓存、少量用户配置 | 低 |
| IndexedDB | 自定义模块、项目、启动组、工具数据等 | 中等 |
| 独立文件及目录 | 服务数据、配置文件、证书、日志等 | 按模块处理 |

相关源码：

- [ConfigManager.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/main/core/ConfigManager.ts)
- [HostFile.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Host/HostFile.ts)
- [Storage.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/util/Storage.ts)

其中，IndexedDB 是这次迁移的重点。

# 二、IndexedDB 数据清单

我检查了直接调用 `localForage` 的地方，以及通过 `StorageGetAsync`、`StorageSetAsync` 间接调用的地方。

## 2.1 核心业务数据

这些是我认为必须迁移的数据。

| Key | 数据内容 | 优先级 |
|---|---|---|
| `flyenv-${typeFlag}-projects` | 各语言及模块的自定义项目 | 🔴 P0 |
| `flyenv-projects-dirs` | 项目目录列表 | 🔴 P0 |
| `flyenv-startup-groups` | 启动组、成员、默认启动组 | 🔴 P0 |
| `flyenv-customer-module` | 用户自定义模块 | 🔴 P0 |
| `flyenv-customer-module-cate` | 自定义模块分类 | 🔴 P0 |
| `flyenv-mysql-manage-key` | MySQL/MariaDB 用户密码、数据库记录、备份目录 | 🔴 P0 |
| `flyenv-cloudflare-tunnel-store` | Cloudflare Tunnel 配置列表 | 🔴 P0 |
| `flyenv-installed-version-notes` | 已安装版本的用户备注 | 🔴 P0 |
| `flyenv-podman-compose-list` | Podman Compose 配置列表 | 🔴 P0 |

这里面有几个需要特别注意。

### 自定义项目

源码：[LanguageProjects/Project.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/Project.ts)

```typescript
localForage.setItem(
  `flyenv-${this.flagType}-projects`,
  JSON.parse(JSON.stringify(this.project))
)
```

实际项目包含的字段非常多。

```typescript
{
  id,
  path,
  comment,
  binVersion,
  binPath,
  binBin,
  isService,
  runCommand,
  runFile,
  commandType,
  projectPort,
  additionalProjectPorts,
  configPath,
  logPath,
  pidPath,
  isSudo,
  envVarType,
  envVar,
  envFile,
  runInTerminal,
  typeFlag
}
```

这些数据无法简单地通过扫描项目目录恢复。

尤其是自定义启动命令、环境变量、端口和运行方式。

迁移程序应该动态匹配 `flyenv-*-projects`，避免硬编码当前支持的语言列表。

### 启动组

源码：[StartupGroupManager.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/StartupGroup/class/StartupGroupManager.ts)

启动组的数据结构大致如下。

```typescript
{
  groups: [
    {
      id,
      name,
      description,
      color,
      continueOnFailure,
      items: [],
      createdAt,
      updatedAt
    }
  ],
  defaultStartupGroupId
}
```

其中成员通过以下字段关联其他数据。

| 成员类型 | 关联字段 |
|---|---|
| 服务版本 | `module`、`versionBin`、`versionPath` |
| 语言项目 | `module`、`projectId`、`projectPath` |

因此迁移时必须保留原始项目 ID，同时处理新旧版本安装路径的映射。

否则即使启动组成功导入，也可能出现成员全部失效的情况。

### MySQL/MariaDB 管理数据

源码：[Mysql/Manage/manage.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Mysql/Manage/manage.ts)

这里是一个比较重要的发现。

当前保存的数据包含：

```typescript
{
  userPassword: {},
  backupDir: {},
  databaseSaved: {}
}
```

其中修改数据库密码后直接执行：

```typescript
this.userPassword[item.bin][user] = password
this.save()
```

也就是说，**这里存储了用户实际设置的数据库密码，包括可能存在的 root 密码，当前这条保存路径没有应用层加密。**

而且使用数据库可执行文件路径作为关联键。

这部分迁移需要单独处理，避免密码出现在日志、迁移报告和普通明文中间文件里。Rust 版本可以顺便考虑接入系统凭据存储。

## 2.2 服务相关配置

| Key | 数据内容 | 优先级 |
|---|---|---|
| `flyenv-postgresql-storage-dir` | PostgreSQL 数据目录映射 | 🔴 P0 |
| `flyenv-minio-storage-dir` | MinIO 数据目录 | 🔴 P0 |
| `flyenv-rustfs-storage-dir` | RustFS 数据目录 | 🔴 P0 |
| `flyenv-consul-storage-dir` | Consul 数据目录 | 🔴 P0 |
| `flyenv-meilisearch-storage-dir` | Meilisearch 数据目录 | 🔴 P0 |
| `flyenv-tomcat-server-root` | Tomcat CATALINA_BASE | 🔴 P0 |
| `flyenv-neo4j-java-bindings` | Neo4j 和 Java 版本绑定 | 🟠 P1 |
| `flyenv-app-env-dir` | Windows 环境变量目录记录 | 🟠 P1 |
| `flyenv-mkcert-store` | mkcert 路径、版本、CA 根目录 | 🟠 P1 |
| `flyenv-podman-bin-dir` | Podman 可执行文件目录，发现读取逻辑 | 🟠 P1 |
| `flyenv-podman-mirrors` | Podman 镜像源 | 🟠 P1 |
| `app-php-disablefunctions` | PHP 禁用函数相关列表 | 🟡 P2 |

**这部分实际上比界面设置重要得多。**

例如 PostgreSQL，用户可能自行指定了一个数据目录。如果迁移时丢失这个配置，新版可能初始化一个新的空数据库目录。

原有数据虽然还在磁盘上，但用户看到的效果就是数据库全部丢失了。

Tomcat 也是一样，之前刚迁移完的 `CATALINA_BASE` 就存储在 IndexedDB 中。

相关源码：

- [Tomcat/setup.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Tomcat/setup.ts)
- [PostgreSql/setup.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/PostgreSql/setup.ts)
- [ServiceManager/EXT/store.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/EXT/store.ts)

## 2.3 工具相关数据

| Key | 数据内容 | 优先级 |
|---|---|---|
| `flyenv-code-library` | 用户保存的代码库 | 🔴 P0 |
| `flyenv-code-playground` | 代码运行工具的标签页、代码、语言环境 | 🔴 P0 |
| `flyenv-markdown-preview` | Markdown 编辑内容及标签页 | 🔴 P0 |
| `flyenv-ai-chat-list` | AI 对话、模型相关状态、Ollama 服务地址等 | 🔴 P0 |
| `flyenv-capturer-setup` | 截图工具设置 | 🟠 P1 |
| `flyenv-tools-imagecompress` | 图片压缩设置、试用时间 | 🟠 P1 |
| `flyenv-search-history-key` | 搜索历史 | 🟡 P2 |
| `flyenv-app-theme` | 应用主题 | 🟠 P1 |

这里要重点关注代码库、AI 对话、Markdown 和 Code Playground。

这些数据可能比较大，也可能包含用户尚未保存到文件的内容，是测试大对象解析能力的主要对象。

## 2.4 用户和许可证相关

| Key | 数据内容 | 建议 |
|---|---|---|
| `flyenv-user-github` | GitHub 用户信息、关联许可证信息 | 迁移后重新校验 |
| `flyenv-ai-start-try-time` | AI 工具试用起始时间 | 保留 |

`flyenv-user-github` 保存的结构为：

```typescript
{
  githubUser: this.githubUser,
  githubLicense: this.githubLicense
}
```

建议保留相关信息，许可证状态仍走 Rust 版本自身的校验逻辑。

## 2.5 插件相关数据

插件同样大量使用了宿主提供的 `StorageSetAsync`。

| Key | 数据内容 |
|---|---|
| `flyenv-kafka-java-bindings` | Kafka Java 版本绑定 |
| `flyenv-opensearch-dev-mode` | OpenSearch 开发模式配置 |
| `flyenv-mssql-settings` | SQL Server 设置 |
| `flyenv-dameng-settings` | 达梦数据库设置 |
| `flyenv-llama-cpp-settings` | llama.cpp 旧版设置 |
| `flyenv-llama-cpp-settings-v2` | llama.cpp 新版设置 |
| `flyenv-llama-cpp-models` | llama.cpp 本地模型索引 |
| `flyenv-plugin-ai-memory-v1` | AI Memory 插件偏好设置 |
| `flyenv-plugin-mysql-cluster-v1` | MySQL 集群配置 |
| `flyenv-plugin-mariadb-cluster-v1` | MariaDB 集群配置 |
| `flyenv-plugin-command-shortcuts-v1` | 自定义快捷命令 |

注意，AI Memory 的这个 Key 保存的是插件偏好设置，实际记忆内容还需要按照插件自己的存储方式处理。

考虑到 FlyEnv-Rust 目前是逐模块迁移，我建议即便某个插件暂时还没迁移，也应该保留其原始配置，等后面模块实现后再导入。

## 2.6 可以直接丢弃的 IndexedDB 缓存

| Key | 内容 |
|---|---|
| `flyenv-podman-image-version` | 镜像版本缓存 |
| `flyenv-podman-image-${image}-versions` | 指定镜像的版本缓存 |

这些数据重新请求即可。

---

# 三、localStorage 数据清单

相比 IndexedDB，localStorage 的重要性低很多。

## 3.1 建议迁移

| Key | 数据内容 | 优先级 |
|---|---|---|
| `flyenv-ai-custom-prompt` | 用户自定义 AI 提示词、语言 | 🔴 P0 |
| `PWS-CONF-STORE` | 配置编辑模式、PHP ini 文件路径映射 | 🟠 P1 |
| `flyenv-init-time` | 应用首次初始化时间 | 🟠 P1 |
| `flyenv-licenses-post-message` | 许可证请求相关消息 | 🟡 P2 |
| `App-Feedback` | 反馈邮箱、国家、发送时间 | 🟡 P2 |

尤其是 `flyenv-ai-custom-prompt`。

源码：[AI/Prompt/setup.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/AI/Prompt/setup.ts)

```typescript
StorageSet(
  'flyenv-ai-custom-prompt',
  {
    lang: PromptSetup.lang,
    customPrompts: PromptSetup.customPrompts
  },
  60 * 60 * 24 * 365 * 100
)
```

虽然使用的是带过期时间的缓存接口，但过期时间设置为了 100 年，实际上属于持久化用户数据。

因此不能简单地认为所有带 `expire` 的数据都可以丢弃。

## 3.2 可以选择性迁移

| Key | 数据内容 |
|---|---|
| `PWS-HOST-TAB` | 站点模块当前标签页 |
| `FlyEnv-Host-Log-Type` | 站点日志类型 |
| `FlyEnv-CodePlay-LeftStyle` | Code Playground 面板布局 |
| `FlyEnv-MarkdownPreview-LeftStyle` | Markdown 面板布局 |
| `PWS-JSON-LeftStle` | JSON 工具面板布局 |
| `FlyEnv-Checked-Proxy` | 是否检查过代理 |
| `flyenv-license-alert-date` | 上一次许可证提醒日期 |

由于 Rust 版本的 UI 实现已经发生变化，面板尺寸等数据完全可以使用新版本默认值。

## 3.3 可以直接丢弃

| Key | 内容 |
|---|---|
| `fetchVerion-${typeFlag}` | 模块版本缓存 |
| `fetchVerion-java-v2` | Java 版本缓存 |
| `fetchVerion-nodejs-all` | Node.js 版本缓存 |
| `fetchVerion-ollama-models` | Ollama 模型列表缓存 |
| `fetchVerion-ai-lang` | AI 语言列表缓存 |
| `fetchVerion-ai-prompt` | 在线提示词缓存 |
| `flyenv-php-extend` | PHP 扩展列表缓存 |
| `pgvector-lasted-tag` | pgvector 最新版本缓存 |

---

# 四、为什么我认为 Rust 直接读取的可行性比较高

这是这次源码分析后最重要的结论。

## 4.1 FlyEnv 没有复杂的 IndexedDB 使用方式

整个项目主要使用 localForage，没有发现业务代码自行创建复杂的 IndexedDB 数据库、索引和事务结构，也没有发现自定义 localForage 实例配置。

localForage 的默认配置如下。[GitHub](https://github.com/localForage/localForage/blob/master/docs/api.md?utm_source=chatgpt.com)

```javascript
{
  name: 'localforage',
  storeName: 'keyvaluepairs',
  version: 1
}
```

因此正常情况下，FlyEnv 的业务数据主要集中在：

```text
IndexedDB
└── localforage
    └── keyvaluepairs
        ├── flyenv-startup-groups
        ├── flyenv-nodejs-projects
        ├── flyenv-customer-module
        ├── flyenv-mysql-manage-key
        ├── flyenv-code-library
        └── ...
```

Rust 迁移程序只需要针对这一种主要存储模式实现读取。

同时兼容 localForage 回退到 localStorage 的情况即可。

## 4.2 数据类型非常简单

源码中大量使用这种方式保存。

```typescript
localForage.setItem(
  key,
  JSON.parse(JSON.stringify(data))
)
```

或者通过统一封装：

```typescript
export const StorageSetAsync = async (
  key: string,
  obj: any,
  second?: number
) => {
  if (!obj) return

  await localForage.setItem(key, {
    expire: second
      ? Math.round(new Date().getTime() / 1000) + second
      : undefined,
    data: obj
  })
}
```

这意味着主要需要支持以下类型。

| JavaScript 类型 | Rust 对应类型 | 难度 |
|---|---|---|
| String | String | 低 |
| Number | serde_json::Number | 低 |
| Boolean | bool | 低 |
| Null | Value::Null | 低 |
| Array | Vec<Value> | 低 |
| Object | Map<String, Value> | 低 |
| Undefined | 自定义处理 | 低 |

在检查到的业务写入点中，没有发现大量依赖 File、Blob、ArrayBuffer、Map、Set 等复杂类型的情况。

这大幅降低了解析难度。

不过这里仍然需要注意，`JSON.parse(JSON.stringify(data))` 保存进去的是 JavaScript 对象，底层仍然经过 V8 序列化，不能直接使用 `serde_json` 读取 LevelDB 的原始字节。

## 4.3 已经存在可用的 Rust 解析库

这次我专门查了一下，已经有针对 Chromium 存储格式的 Rust 实现。

| Rust Crate | 用途 | 推荐程度 |
|---|---|---|
| [chromium-storage-indexeddb-core](https://crates.io/crates/chromium-storage-indexeddb-core) | Chromium IndexedDB 解析 | ★★★★★ |
| [blob-decoder](https://docs.rs/blob-decoder/latest/blob_decoder/v8_value/) | Blink/V8 序列化数据解析 | ★★★★ |
| [leveldb-forensic](https://crates.io/crates/leveldb-forensic) | Chromium localStorage 等数据读取 | ★★★★ |
| [browser-forensic-storage](https://docs.rs/browser-forensic-storage/latest/browser_forensic_storage/indexeddb/) | Chromium 存储格式解析参考 | ★★★ |
| [rusty-leveldb](https://crates.io/crates/rusty-leveldb) | 通用 LevelDB 读取 | ★★★ |

其中最值得关注的是：

### chromium-storage-indexeddb-core

[文档地址](https://docs.rs/chromium-storage-indexeddb-core/latest/chromium_storage_indexeddb_core/)

这个库已经实现了：

- LevelDB 原始记录读取
- IndexedDB KeyPrefix 解析
- Database ID 解析
- Object Store ID 解析
- 数据库及对象仓库名称解析
- IndexedDB Key 解码
- Blink/V8 数据反序列化
- 无法解析的数据保留原始字节及错误信息

直接提供 `read_dir()` 和 `decode_records()` 等接口。[Rust](https://docs.rs/chromium-storage-indexeddb-core/latest/chromium_storage_indexeddb_core/?utm_source=chatgpt.com)

从功能描述来看，和 FlyEnv-Rust 的需求高度吻合。

但是目前我只核对了它的文档和接口能力，尚未使用真实 FlyEnv 数据进行编译和兼容性测试，正式引入前还需要核对许可证、依赖规模及跨平台支持。

---

# 五、真正需要解决的技术问题

我认为主要有以下五个。

## 5.1 必须正确处理历史记录和删除记录

这是使用上述 Rust 解析库最大的风险之一。

LevelDB 物理文件中可能同时存在：

```text
序列号 100：flyenv-startup-groups = [A]
序列号 120：flyenv-startup-groups = [A, B]
序列号 150：flyenv-startup-groups = [B]
序列号 180：flyenv-startup-groups = DELETE
```

一些面向数据恢复的解析库会把这些记录全部返回，包括旧版本和删除记录。上述 IndexedDB 解析库的文档也明确说明了这一行为。[crates.io: Rust Package Registry](https://crates.io/crates/chromium-storage-indexeddb-core?utm_source=chatgpt.com)

迁移程序需要恢复数据库当前有效的逻辑状态。

否则可能出现：

- 用户删除的项目重新出现。
- 用户修改过的密码恢复为旧密码。
- 已删除的启动组重新出现。
- 旧配置覆盖新配置。

需要结合有效文件集、序列号、删除标记等信息处理，不能简单地遍历所有 `.ldb` 文件后取最后一条记录。

## 5.2 大对象压缩及外部 Blob

即便 FlyEnv 自己没有显式保存 Blob，Chromium 仍可能对较大的 IndexedDB 数据进行 Snappy 压缩，并将超过一定大小的数据转移到外部 Blob 文件。[Git at Google](https://chromium.googlesource.com/chromium/src/%2B/b62e33f47930b144cb1eb047a4921949a38df024/third_party/blink/renderer/modules/indexeddb/idb_value_wrapping.cc?utm_source=chatgpt.com)

需要重点测试：

- AI 聊天记录。
- Code Library。
- Markdown 长文本。
- 大量自定义项目。
- Code Playground。
- 大量启动组。

这是我认为整个解析过程中最大的不确定性。

## 5.3 存储目录存在历史兼容问题

源码：[src/main/index.ts](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/main/index.ts)

目前 FlyEnv 有这样一段逻辑。

```typescript
if (is.production() && !isLinux()) {
  if (process.env?.PORTABLE_EXECUTABLE_DIR) {
    const portableDataPath = path.join(
      process.env.PORTABLE_EXECUTABLE_DIR,
      'FlyEnv-Data'
    )

    app.setPath('userData', portableDataPath)
    app.setPath('sessionData', portableDataPath)
  } else {
    const appData = app.getPath('appData')
    const oldPath = path.join(appData, 'PhpWebStudy')

    if (existsSync(oldPath)) {
      app.setPath('userData', oldPath)
      app.setPath('sessionData', oldPath)
    }
  }
}
```

因此 Rust 版本需要兼容以下目录。

| 平台 | 候选目录 |
|---|---|
| macOS | `~/Library/Application Support/PhpWebStudy` |
| macOS | `~/Library/Application Support/FlyEnv` |
| Windows | `%APPDATA%\PhpWebStudy` |
| Windows | `%APPDATA%\FlyEnv` |
| Windows 便携版 | `<安装目录>\FlyEnv-Data` |
| Linux | `$XDG_CONFIG_HOME/FlyEnv` 或 `~/.config/FlyEnv` |

尤其是从 PhpWebStudy 一路升级过来的老用户。

如果同时存在多个目录，应优先复现旧版实际的路径选择规则，并验证内容，避免误导入旧数据。

## 5.4 原始值和包装值需要分别处理

FlyEnv 当前实际上有两种 IndexedDB 数据格式。

**直接保存类型**

```json
{
  "userPassword": {},
  "backupDir": {},
  "databaseSaved": {}
}
```

**StorageSetAsync 包装类型**

```json
{
  "expire": 1799999999,
  "data": {
    "groups": []
  }
}
```

Rust 需要根据 Key 明确区分这两种格式。

不建议简单判断是否存在 `data` 字段，因为业务对象本身也可能存在同名字段。

## 5.5 关联关系恢复

这部分属于业务迁移问题，即使完全正确地读取了 IndexedDB 也需要解决。

例如：

- 自定义模块与模块分类。
- 项目与运行时版本。
- 启动组与项目 ID。
- 启动组与服务版本路径。
- MySQL 密码与数据库可执行文件路径。
- Tomcat 与 CATALINA_BASE。
- Neo4j、Kafka 与 Java 版本。
- PostgreSQL 与数据目录。

**我认为这部分实际开发工作量可能比 IndexedDB 解码本身更大。**

---

# 六、我建议的 FlyEnv-Rust 迁移架构

考虑到你现在采用逐个模块迁移的方式，我建议将旧版数据读取独立做成一个 Rust crate。

例如：

```text
crates/
└── flyenv-legacy/
    ├── Cargo.toml
    └── src/
        ├── lib.rs
        ├── discovery.rs
        ├── snapshot.rs
        ├── local_storage.rs
        ├── indexed_db.rs
        ├── decoder.rs
        ├── catalog.rs
        ├── migrate.rs
        ├── report.rs
        └── error.rs
```

各文件职责如下。

| 文件 | 职责 |
|---|---|
| `discovery.rs` | 查找旧版 FlyEnv 数据目录 |
| `snapshot.rs` | 创建一致、受保护的数据库副本 |
| `local_storage.rs` | 解析 localStorage |
| `indexed_db.rs` | 解析 IndexedDB |
| `decoder.rs` | V8 解码、压缩及特殊类型处理 |
| `catalog.rs` | 记录所有已知 Key 和数据结构 |
| `migrate.rs` | 调度业务数据迁移 |
| `report.rs` | 生成脱敏迁移结果 |
| `error.rs` | 错误分类和恢复 |

对外提供一个简单的接口，下面是我建议的接口设计。

```rust
let legacy = LegacyStorage::discover()?;

let snapshot = legacy.snapshot()?;

let projects = snapshot.indexed_db()
    .get("flyenv-nodejs-projects")?;

let groups = snapshot.indexed_db()
    .get_wrapped("flyenv-startup-groups")?;

let tomcat = snapshot.indexed_db()
    .get("flyenv-tomcat-server-root")?;

let config = snapshot.local_storage()
    .get_json("PWS-CONF-STORE")?;
```

其他业务模块完全不需要了解 Chromium、LevelDB、V8 的细节。

## 迁移流程

```mermaid
flowchart TD
    A["FlyEnv-Rust 首次启动"] --> B["检测旧版数据目录"]
    B --> C{"发现旧版数据？"}
    C -->|否| D["使用新版本默认配置"]
    C -->|是| E["确认旧版已经退出"]
    E --> F["创建只读迁移快照"]
    F --> G["读取 user.json 和 host.json"]
    F --> H["解析 localStorage"]
    F --> I["解析 IndexedDB"]
    G --> J["建立旧版数据集合"]
    H --> J
    I --> J
    J --> K["导入已支持的业务模块"]
    K --> L["校验路径与关联关系"]
    L --> M["保存迁移状态和脱敏报告"]
    M --> N["保留尚未支持的模块数据"]
```

## 支持按模块延迟迁移

这一点对于你当前的开发进度尤其重要。

假设 FlyEnv-Rust 第一版只完成了 Nginx、Apache、PHP、MySQL、Tomcat 等模块。

旧版还有大量其他模块的数据。

可以维护一个迁移状态记录。

```json
{
  "sourceVersion": "4.21.2",
  "migrationVersion": 1,
  "modules": {
    "host": "completed",
    "mysql": "completed",
    "tomcat": "completed",
    "startup-group": "pending",
    "code-library": "pending",
    "ai": "pending",
    "podman": "pending"
  }
}
```

后续 Rust 版本完成某个模块时，再自动导入对应数据。

每个模块独立迁移、独立校验、独立标记完成，并避免重复迁移覆盖用户已经在新版修改的数据。

旧版原始数据始终保留。

---

# 七、建议先做一个独立的 PoC

在正式开发完整迁移功能之前，我建议先让本地 Codex 完成一个独立的 Rust 命令行程序，验证底层读取能力。

例如：

```bash
cargo run -p flyenv-legacy -- inspect
```

预期输出类似下面这样，这里仅为示例。

```text
FlyEnv Legacy Storage Inspector

Source: PhpWebStudy
Backend: LevelDB

Local Storage
  Total keys:             32
  Decoded:                32
  Failed:                  0

IndexedDB
  Database: localforage
  Store: keyvaluepairs

  Total live keys:        46
  Decoded:                46
  Failed:                  0

  flyenv-startup-groups         Object
  flyenv-nodejs-projects        Array
  flyenv-mysql-manage-key       Object
  flyenv-tomcat-server-root     Object
  flyenv-code-library           Object
  flyenv-ai-chat-list           Object
```

默认只显示 Key、类型、大小、数量和解析状态，避免输出密码及具体用户内容。

同时在旧版 Electron 中，通过 localForage 的官方 API 生成测试基准，与 Rust 读取结果逐项比对。

重点验证：

- [ ] 中文、英文、Emoji、特殊字符。
- [ ] 多层嵌套对象和数组。
- [ ] 数字、布尔值、空值和 undefined。
- [ ] 反复修改同一条记录。
- [ ] 删除后的记录。
- [ ] 尚在 WAL 日志中的最新数据。
- [ ] Snappy 压缩数据。
- [ ] 超大对象及外部 Blob。
- [ ] localForage 的包装数据。
- [ ] macOS、Windows、Linux 真实数据目录。
- [ ] 读取过程中原数据库文件完全不变。

只要这个 PoC 能够通过真实数据验证，后面的事情就都是常规业务迁移了。

---

# 八、最终可行性评估

以下是基于当前源码和现有 Rust 解析库能力的工程评估，尚未经过真实数据库实测。

| 项目 | 可行性 | 开发难度 |
|---|---|---|
| 读取 user.json | 极高 | ★ |
| 读取 host.json | 极高 | ★ |
| 读取 localStorage | 极高 | ★★ |
| 读取普通 IndexedDB 对象 | 高 | ★★★ |
| 读取启动组和自定义项目 | 高 | ★★★ |
| 读取数据库管理配置 | 高 | ★★★ |
| 读取插件配置 | 高 | ★★★ |
| 读取大体积 AI 对话和代码库 | 待验证 | ★★★★ |
| 正确恢复 LevelDB 当前有效状态 | 高 | ★★★★ |
| 完整恢复跨模块业务关联 | 高 | ★★★★ |
| 兼容所有历史 Electron 版本 | 存在不确定性 | ★★★★★ |

三种迁移方案重新对比：

| 对比项 | Rust 直接读取 | Electron 提前导出 | 携带 Electron 迁移工具 |
|---|---|---|---|
| 用户无感升级 | ✅ | 有条件 | ✅ |
| 支持跨版本直接升级 | ✅ 已验证格式 | ❌ | ✅ 已验证格式 |
| 支持覆盖安装 | ✅ 保留数据目录即可 | 有条件 | ✅ |
| 无需 Electron 运行环境 | ✅ | ❌ 导出时需要 | ❌ |
| 不增加 Electron 体积 | ✅ | ✅ | ❌ |
| 初期开发成本 | 中高 | 低 | 中 |
| 底层格式兼容风险 | 较高 | 低 | 较低 |
| 适合 FlyEnv-Rust | **首选验证** | 备用 | 最后兜底 |

**我的最终建议是，优先做纯 Rust 读取方案。**

FlyEnv 的情况有一个很大的优势。等 Rust 版本正式接替 Electron 版本后，旧版存储格式的范围就基本固定了。你只需要兼容 FlyEnv 历史上实际使用过的 Electron 存储格式，无需长期跟进 Chromium 后续的每一次存储格式变化。

这个功能值得作为 FlyEnv-Rust 的一项独立基础设施提前完成。后续每迁移一个模块，就可以同时完成该模块的旧版数据兼容和迁移验收。