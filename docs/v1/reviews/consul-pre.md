# Consul 的原版调查

固定原版 `c39c72d` 在服务治理分类注册 Consul。四个真实标签为服务、版本管理、配置和日志。侧栏开关、启动组和托盘消费同一安装与服务状态。运行时的 Web UI 按当前选中版本的 JSON `ports.http` 生成回环地址，合法端口为 1–65535，缺失、无效或配置无法读取时用 8500。数据目录按绝对程序路径记录在 `flyenv-consul-storage-dir`，默认是 `consul-<major>-data`，切换目标只改变后续启动参数。

| 原版链路 | 迁移验收 |
| --- | --- |
| `Consul` fork、通用版本功能 | Unix 从目录与包管理器识别 `consul version`；Windows 查找 `consul.exe`。版本库有静态包、Homebrew 的 `consul` 与 MacPorts 的 `consul` 版本族。按平台包、可信摘要、实际二进制和安装缓存分别验收。 |
| `initConfig`、Conf 和 Log | 用主版本区分有效 JSON、默认模板及数据；日志原版为共享 `consul.log`。默认单服务器、回环客户端、启用 Web UI。Windows 显式用 BoltDB 避免 WAL 目录 fsync 失败。验证保留旧配置、选中版本、重开、外部文件冲突和轮转日志。 |
| `_startServer`、Base 停止 | 原版传入实际配置、数据、日志、`-bind` 和 PID 文件，普通用户可用。迁移沿用现有前台监管，需从真实启动身份与监听确认就绪。业务停止观察进程退出和端口回收；对新配置预检失败、候选启动晚失败、超时和换代分别验收。 |
| `Index.vue`、`aside.vue`、`setup.ts`、`mcpToolMetadata` | 运行后提供 UI 链接及数据目录操作，侧栏和启动组使用相同目标及数据目录。原版 MCP 注册服务控制、软件查询和安装。MCP 消费者、真实 Finder/浏览器动作、原版同状态对照单独复验。 |

历史 `34b874db` 加入 Web UI 端口解析。`1e1782a4` 把 Consul 优雅停止等待上限从通用 10 秒调整为 60 秒。固定源码的 `consul-stop-test.ts` 验证 16 秒延迟退出、快速退出和超时保留活 PID 及两份登记；`885e2c2b` 删除前的 `service-web-panel-test.ts` 核对运行时按钮及 `ports.http`。两个脚本在独立源码归档、私有 HOME 和 Node 22 均通过。第一遍测试加外层 macOS 进程沙箱时，原版 `ps` 调用被拒绝；复跑用实际系统 `ps` 和专属子进程夹具。

两个真实官方 darwin-arm64 归档按发布方 SHA256 校验。运行固定原版 `initConfig` 生成每个主版本的文件，临时配置仅启用私有回环监听并关闭更新检查。Consul 1.22.7 的 PID 90554、90569 在 TCP 65192、UDP 65196 验证 Web、KV、DNS；2.1.1 的 PID 90625、90638 在 TCP 65328、UDP 65332 重复同一流程。两套都能重启读回各自 KV，PID 文件随退出删除，全部本次 TCP 及 UDP 端口释放。[1.22.7 摘要](https://releases.hashicorp.com/consul/1.22.7/consul_1.22.7_SHA256SUMS) · [2.1.1 摘要](https://releases.hashicorp.com/consul/2.1.1/consul_2.1.1_SHA256SUMS)

使用原版默认单服务器配置时，`SIGINT` 关闭进程及端点后实际退出码为 1。显式启用中断时离开集群后，正常离开返回 0。停止状态必须核对已知 PID、子进程及监听，保留实际退出码和等待上限。[1.22.7 信号处理](https://github.com/hashicorp/consul/blob/v1.22.7/command/agent/agent.go#L258-L287) · [2.1.1 信号处理](https://github.com/hashicorp/consul/blob/v2.1.1/command/agent/agent.go#L258-L287)

```sh
python3 tests/parity/verify-original-consul.py --original FLYENV --node NODE22 --consul CONSUL_1 CONSUL_2 --historical
```

独立前审、正式 Rust/NSH 接入和普通窗口验收待完成。
