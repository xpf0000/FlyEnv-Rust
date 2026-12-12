# Consul 普通窗口

macOS 15.0.1 arm64，原版 c39c72d。普通 App.tsx 和 Native Shell 开发宿主，后端 0829411。[原版同状态截图与交互](original/consul/README.md) · [服务后端](consul-backend.md) · [前审](../../reviews/consul-pre.md)

```sh
python3 tests/ui/verify-consul.py --bin /path/to/consul --screenshots-dir "$(mktemp -d)"
```

- 私有 legacy/app 放入真实 Consul 2.0.3 副本。首次运行发现占位与正式注册重复，删除 Consul 占位，并保持后续模块的原版排序。架构测试夹具补回转为正式模块的 Tomcat 和两个服务治理模块。注册测试、runtime、架构反例、nsh check、桥自测 43 个类型和 104 个方法、应用和扩展 Clippy 通过。
- 从侧栏选择、首次读取 JSON 与默认文件相同、粘贴后 ⌘S 保存、启动、运行态工具路径、配置和共享日志、停止隐藏及重开均通过。独立视觉复核使用 W22wQnaF 的相同配置和日志，节点名 flyenv-consul-ui，PID 29597、30031，HTTP 65446。原版和新版运行图标均按主题成功色显示。原版配置缩略图和日志折行仍有差异，当时版本页未接入。
- 7DyFX8gl 的重开 PID 31631 复现了替换程序后旧行误停，普通 stop 在应用路由没有 bin。修正后 Consul 和 etcd 共用按行 stopVersion 的选择，只有独立的进程停止入口可以处理已失去安装身份的成员。6j1XD6YN 重跑 PID 32612 和 33711，HTTP 50175、RPC 50176、Serf 50177 和 50178、DNS 50179。两次核实本机 Web 页面、leader、真实 DNS A 结果和 KV。第二次保留新 PID 和旧数据。替换文件后按旧行停止被拒绝，原 PID 和 KV 仍在。刷新后从单独的 Stop 入口停止，PID 文件消失，五个 TCP 端点关闭，JSON 保持原文。
- 目录选择由 macOS 文件选择器传入 Rust。桥测试验证选定值可回读、拒绝普通请求注入任意路径。尚未实际点击系统文件选择器、Finder 或外部浏览器。窗口请求直接访问私有 HTTP 端点。只验证自有端口与数据，不改变系统软件。

共享行停止逻辑的回归使用 tests/ui/verify-etcd.py。3.6.14 与 3.7.1 两个正式窗口的切换、日志、KV、旧行拒绝及单独停止通过。

## 初审后的服务与日志回归

按原版 Module.resetCurrentVersion 与 Consul/Index.vue，普通有效扫描无当前候选时回退首个可用程序，版本文字不单独选择程序。服务工具取实际运行成员，安装身份丢失时隐藏。版本配置仍使用主版目标，日志直接使用共享 consul.log。原生组件中直接向 BoundFile 传入类实例曾使日志页出现 RangeError。改为直接挂载公共 LogView 后复跑通过。

lIGStvk5 使用同一 2.0.3 副本和固定测试节点。四标签普通窗口经过两次真实启动，PID 64820、70467，HTTP 58562、RPC 58563、Serf 58564 与 58565、DNS 58566。未手选版本即持久化当前路径，两次打开均核对磁盘选择。按旧行停止时保持 PID、KV，刷新后 Web 入口消失，单独停止通过。停服后把旧路径移到另一个安装目录，刷新后回读 preferences.json 指向新目标。再移走最后的程序、刷新，仍可打开共享日志编辑器并验证日志文件非空。系统窗口服务、配置与日志来自同一临时数据根。后端存储缺失与身份回归见[存储实测](consul-backend.md)。
