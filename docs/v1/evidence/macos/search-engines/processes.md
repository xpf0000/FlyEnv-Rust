# 从终端核对服务和进程

[复现命令和测试条件](README.md#如何复现) · macOS arm64

下列片段取自各次实测的标准输出，只保留可复核的版本、回环端口、进程和断言结果。PID 和端口由隔离测试分配，每次复跑会变化。不同小节的进程不是同一次启动。

## 实际发行程序

Elasticsearch 分别创建索引，重开相同数据目录后读回。每个版本的两次启动使用同一对端口。启动器和执行引擎的 JVM 分别核验。

```text
8.19.27 create: HTTPS 60504, transport TLS 60505, launcher 92904, JVM 92926
8.19.27 read: HTTPS 60504, transport TLS 60505, launcher 93233, JVM 93255
9.6.0 create: HTTPS 60619, transport TLS 60620, launcher 93581, JVM 93624
9.6.0 read: HTTPS 60619, transport TLS 60620, launcher 94244, JVM 94268
```

Meilisearch、Typesense 从实窗切换两个版本后检查各自的索引。ZincSearch 单独测试中英文窗口、认证以及浏览器跳转。

```text
Meilisearch ['1.51.0', '1.24.0'], private loopback port 57859, distinct PIDs 16631 and 16682, both indexes survived restart.
```

```text
Typesense private API 57958 / peer 57959; release and owned PIDs [('30.2', 17196, 17531), ('29.1', 18060, 18421)]; indexed document persisted, both ports released.
```

```text
en 0.4.10: owned PID 32535; clicked http://127.0.0.1:60021/; HTTP redirected to ./ui/
zh 0.4.10: owned PID 33504; clicked http://127.0.0.1:60021/; HTTP redirected to ./ui/
en 1.0.0-beta3: owned PID 34597; clicked http://127.0.0.1:60430/; HTTP redirected to ./ui/
zh 1.0.0-beta3: owned PID 35543; clicked http://127.0.0.1:60430/; HTTP redirected to ./ui/
```

OpenSearch 使用本机的 JVM 和 Node。宿主用例覆盖旧设置、控制台复用和联停。

```text
OpenSearch settings import retained the wrapper, custom directory and exact note
Dashboards 127.0.0.1:5602, Node 87801, reuse, retirement and stale generation verified
OpenSearch 3.9.0 JVM 87677 at 127.0.0.1:59905, transport 127.0.0.1:59906, configuration and stop verified
```

## 由启动组、侧栏和托盘操作

每项依次从组内启动、在侧栏停止，再从侧栏启动。原样保存保留进程，更改配置后再检查换代和端口。最后从托盘停止。下列 OpenSearch 行使用隔离启动脚本，不占 TCP 端口。

```text
elasticsearch group to sidebar 27209 (56203, 56204) released
elasticsearch unchanged save skipped, changed save restarted 28191 (56203, 56204) to 28466 (56293, 56204)
elasticsearch sidebar to tray 28466 (56293, 56204) released, preferred executable preserved
```

```text
meilisearch group to sidebar 26034 (56065,) released
meilisearch unchanged save skipped, changed save restarted 26400 (56065,) to 26514 (56186,)
meilisearch sidebar to tray 26514 (56186,) released, preferred executable preserved
```

```text
typesense group to sidebar 29059 (56322, 56323) released
typesense unchanged save skipped, changed save restarted 29352 (56322, 56323) to 29591 (56424, 56323)
typesense sidebar to tray 29591 (56424, 56323) released, preferred executable preserved
```

```text
zincsearch group to sidebar 30965 (56596,) released
zincsearch unchanged save skipped, changed save restarted 31078 (56596,) to 31153 (56644,)
zincsearch sidebar to tray 31153 (56644,) released, preferred executable preserved
```

```text
opensearch group to sidebar 31689 () released
opensearch unchanged save skipped, changed save restarted 31797 () to 31878 ()
opensearch sidebar to tray 31878 () released, preferred executable preserved
```

## 超时后再次停止

这组测试用故意延迟响应停止请求的进程检查归属。第一次超时后，界面保留停止入口。以下为再次停止的结果。[错误状态和重试截图](service-table.md)

```text
meilisearch retry released 1104 (53896,)
typesense retry released 1688 (54005, 54006)
zincsearch retry released 2251 (54079,)
opensearch retry released 2844 ()
elasticsearch retry released 3366 (54170, 54171)
```

## MCP 操作

四个内置模块复验已安装版本的安装重试、文件清单和显式版本选择。Meilisearch 使用独立用例，核对 MCP 按命令指定的版本使用默认工作目录，保留页面偏好和自定义目录。

```text
meili_start_uses_the_requested_executable_and_fork_default_without_moving_the_ui ... ok
MCP elasticsearch 8.19.27, install retry, unchanged binary, 3 configs, 4 logs
MCP meilisearch 1.24.0, install retry, unchanged binary, 2 configs, 2 logs
MCP typesense 30.2, install retry, unchanged binary, 2 configs, 1 logs
MCP zincsearch 0.4.10, install retry, unchanged binary, 2 configs, 2 logs
MCP typesense 29.1 started Some(96556), restarted Some(96746), stopped
MCP zincsearch 0.4.10 started Some(96932), restarted Some(96951), stopped
MCP elasticsearch 8.19.27 started Some(97087), restarted Some(97991), stopped
```
