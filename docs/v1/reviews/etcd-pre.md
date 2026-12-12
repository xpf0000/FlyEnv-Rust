# etcd 的原版调查

etcd.server-lifecycle · 独立前审 audit/etcd-service-macos（a24d97a），限已安装的 macOS 单成员服务。

固定原版 `c39c72d` 把 etcd 登记在服务治理分类。页面顺序为服务、版本管理、设置文件、日志、错误日志。原版版本库开放 Static，隐藏 MacPorts，Homebrew 的公式是 `etcd`。Unix 探测 `etcd --version`、Windows 探测 `etcd.exe`。静态安装提平发行归档，须保留实际服务器和发行一同提供的 `etcdctl`、`etcdutl`。

`fork/module/ETCD/index.ts` 生成共享 `etcd.yaml` 及对应 `.default`。默认 etcd 名称为 `etcd-flyenv-test`，原版不写数据路径。模块传给公共 spawn 的 baseDir 用来放配置、PID 和日志；实际子进程工作目录由 `param.cwd ?? dirname(bin)` 决定。Etcd 没有传 cwd，数据落在所选安装目录的 `etcd-flyenv-test.etcd`。启动为 `--config-file` 的结构化参数，`4ce79270` 将 Unix 改成与 Windows 同样的启动契约。原版在 2379/2380 对所有网卡监听，公布地址为回环。原生默认应明确限制本地监听，读取现有资料时保留原配置和版本归属，专门验证原数据路径、换版或不可兼容状态。外部集群、TLS 与认证另按真实原版入口核查。

`c9264299` 增加配置文件和两个按完整版本命名的启动日志。原版配置显示默认文件，无常用字段。stdout 和 stderr 是独立标签，默认 etcd 将自身日志写到 stdout。Base 在 Unix 为 etcd 发送 SIGTERM，使用十秒上限，必须核对原 PID/退出而后清理登记。侧栏、公共工具和托盘需要读同一受管实例，版本管理、锁和日志操作使用现有公用契约。

真实 3.6.14 和 3.7.1 通过固定原版 `initConfig()` 生成配置。仅在隔离副本换成私有回环地址和端口，直接启动夹具显式选用临时配置目录为 cwd，覆盖的是此种私有布局下的重开；原版实际安装目录语义由下列独立 spawn 复核。3.6.14 在进程 98083、98090 持有 55265/55266，3.7.1 在 98100、98109 持有 55283/55284。两组真实 `etcdctl` 都观察到领导者、写入和重启重新读回，`lsof` 核对客户端和 peer 由对应进程持有，SIGTERM 后监听全部释放。首次复跑观察到 3.6.14 完成关闭并写入日志后由信号终止，退出状态为 -15；只看零退出码会把正常停止误判为失败。

```sh
python3 tests/parity/verify-original-etcd.py --original FLYENV --node NODE22 --etcd ETCD_36 ETCD_37
```

## 独立前审裁决

批准实施 **macOS 已安装 etcd 的单成员普通用户服务**。证据覆盖 darwin/arm64 的 3.6.14（fc04cf7）与 3.7.1（5e7fd0d），机器为 macOS 15.0.1。产品验收从原生正常页选择已验证行，经过配置、启动、两条日志、停机、应用重开并读回实际 KV。实现完成后仍需独立后审。

- **发现与选择。** Unix 的 versionLocalFetch 把用户目录、PATH 中的 `which etcd`、Homebrew Cellar、AppDir 等加入分层发现；检查目录根、bin 和 sbin。典型静态安装为 `AppDir/etcd/<version>/etcd`。相同 realpath 去重，相同版本的不同真实可执行文件应可单独辨认。解析精确服务器 `etcd Version:`，共享成功缓存依赖文件指纹，失败可重试，按数值版本排序。实测原版仅有 etcdctl banner 的文件 version 为空却 enable=true（代码以 undefined 和 null 作比较）；新 provider 应保留失败行的诊断，仅允许有效 server 行启动。真实 symlink 和实际文件只产生一条成功行。checkVersion 观察 currentVersion，原版尚未选定时指向版本管理。此段先交付已安装用户路径，另跟踪完整首入来源页。
- **YAML 与数据目录。** 独立实跑固定 Etcd._startServer → serviceStartSpawn：缺省 data-dir 为所选 bin 所在目录的 `<name>.etcd`，成员实际库为 `member/snap/db`；显式相对 data-dir、wal-dir 均相对于同一安装目录，即使 YAML 和二者位于不同目录。合法 YAML 的带空格引号路径、尾部注释及换行不应变值。主配置存在且模板已删除时，重入 initConfig 不补模板。原文编辑须保留合法 YAML，解析器须识别其实际类型、路径和监听；无法安全处理的配置在启动前给出具体错误，保留原文和正在服务的实例。
- **私有布局与旧库。** 首次为两份已验证发行版建立相互独立的私有数据根，保留同一个编辑文档。对新增私有实例明确所用 data-dir、wal-dir、客户端与 peer 回环地址。已有旧配置的相对路径解释仍按原安装目录；应在迁移或拒绝信息中指明实际路径。拒绝不同发行版接管已有成员库、未知非空目录及未授权外部日志/WAL；版本选择、扫描、失败和软件删除均应保留数据。同版持久化需跨服务与应用重开。显式旧库导入另需选择来源、确认停止、成员版本/所有权与备份或快照验证，在私有副本上完成恢复及回读后才能声称支持。不得扫描旧用户数据库内容来证明发现、启动或迁移成功。
- **两端口与回收。** 原生默认限定回环；客户端和 peer 需均由实际子进程持有，至少一次真实 endpoint status 有 leader 及健康写读。两个外部监听冲突、坏 YAML、目录或日志不可写均应能测试，仍可预检时保留原 PID/KV。候选迟发失败回报候选、原实例与恢复结果。区分普通行切换和组的具名 owner。原版 Etcd 未注册 _stopSearchName，从模块/应用 PID 登记和拥有标记核验目标；以 TERM 发给已证实的进程、等待十秒，严格停止后清登记。独立验证中的 TERM 直接发给原版启动回执对应 PID；未调用生产 Helper。
- **入口及日志。** 原版配置为 YAML 原文、可读取 .default、无常用表单，两独立日志标签用当前选中版本读取；配置文件清单包含两个文件，日志清单在缺版本时为空。日志历史归档及追加读取不得让上一次启动的错误冒充本次失败。冲突、文件丢失/替换、过时保存及清空确认，须由已有效的公共版本文档能力处理。侧栏/托盘使用同一服务状态。Homebrew 公式 etcd 和原版 Static 为后续来源工作包，本模块原版关闭 MacPorts。TLS/鉴权/多成员/备份导入/Podman 及其他平台分别验收。

### 独立实机证据

```sh
python3 tests/parity/verify-etcd-fork-cwd.py \
  --original /path/to/FlyEnv --node /path/to/node22 \
  --etcd /path/to/3.6.14/etcd /path/to/3.7.1/etcd
```

此夹具从固定提交归档原代码，把两真实程序分别复制到临时带空格的安装目录；临时 HOME、配置目录与安装目录相互分开。它调用实际 allInstalledVersions、initConfig 和 _startServer，按原启动回执及 ps/lsof 核对 bin、配置参数和两个监听，通过发行版自带的 etcdctl 写入/读取，结束后回收。外发限定回环。默认及显式相对目录均实测同版停止后再次启动，两个数据集的 KV 互不覆盖。独立复跑退出 0。

| 安装版 | 客户端 / peer | 默认目录首次 / 重开 PID | 显式 data-dir + wal-dir 首次 / 重开 PID |
| --- | --- | --- | --- |
| 3.6.14 | 49650 / 49651 | 92191 / 92277 | 92296 / 92344 |
| 3.7.1 | 49681 / 49682 | 92488 / 92531 | 92665 / 92722 |

历史 817241a3 引入共享版本探测缓存，其历史树的 scripts/bin-version-cache-test.ts 由本机 Node 22 运行退出 0。固定提交的 scripts/service-start-diagnostics-test.ts 在独立归档中复跑 8/8，涵盖 c1e56ebc 的当次错误、历史多字节日志隔离及 86ff55af 的退出码/信号、存活 PID。96a8f0bf 的 macOS 公共启动路径保留不可写历史日志的处理，首段仅使用应用私有日志目录。上述实机检查未接触已有用户成员目录。
