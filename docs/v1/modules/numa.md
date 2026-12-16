# Numa · macOS

基准 ../FlyEnv c39c72d 的 src/render/components/Numa、src/fork/module/Numa、static/tmpl/numa*.toml，交叉核实[独立前审 NUP01–10](../reviews/numa-pre.md)。与内置 DNS 分开，服务由所选官方二进制提供。

- NUM1 dnsServer 组顺序 1，numa.svg 28 点，启停、托盘与启动组。Index.vue 顺序服务、版本、配置、日志；进入 checkVersion，无可用版本转版本页。运行中服务栏左侧绿色 20 点 http，访问 127.0.0.1 的 api_port，默认 5380。
- NUM2 原版 versionLocalFetch 自定义目录、系统及应用安装路径，numa --version 解析、无效项、排序、去重。保留批量目录和版本缓存、选择及版本备注。
- NUM3 只接官方静态成品和 Homebrew。原版 brew tap 查询及 razvandimescu/tap 归包管理器。one-env mac 架构索引非空缓存一小时，每次重验缓存包、已安装目录和摘要。验证官方 GitHub 发布件，取消和失败清理暂存。首次只读 arm 请求有 24 条。官方 0.25.4 macos-aarch64.tar.gz 为单文件 numa，摘要 d4301bb0787800cef63dc92e370f0894f01a4634bb928ed6974aa9bf16d95160，隔离 HOME 返回 numa 0.25.4。
- NUM4 模板语言由设置决定，首次写 numa.toml、numa.default.toml，展开独立 data 路径。原文编辑器 INI 语法，无常用，链接 https://numa.rs/。恢复默认也展开数据目录。日志只指当前版本 numa-版本-start-error.log，清空前核对身份。
- NUM5 按 serviceStartSpawn 在 bin 父目录执行所选二进制，唯一参数为配置绝对路径。沿用 OwnedService、启动后 500ms 早退检查、TERM 及 10s 退出确认，停服不杀同名外部进程。运行时保护卸载，留存配置和数据。历史 043533fa 存活 3 秒、无启动脚本、停止确认，原版 numa-stop-test.ts 在 macOS 跳过，不作为通过依据。实测只在隔离目录、回环高端口、关闭外部订阅和代理。
