# Zig 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## ZIG1

[独立前审](../../../../reviews/language-runtime/zig-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Zig/Index.vue)

PARITY module.zig ZIG1 ZIG1.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Zig 依次展示项目、服务、版本，三种宽度实窗都能返回项目。两个项目通过侧栏启停，也在经典托盘隐藏窗口后确认所属模块。

PARITY module.zig ZIG1 ZIG1.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无 Rustup 或 SDKMAN 页签，无关服务保持各自 PID。项目行与已装表分别操作，未出现每份安装对应的服务开关。

## zig.runtime-installations

[独立前审](../../../../reviews/language-runtime/zig-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/ServiceManager/base.vue)

PARITY module.zig zig.runtime-installations zig.runtime-installations.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Zig 探测稳定和开发版本，在服务表中作为不可点击的版本文本显示。原生路径、环境、别名、备注和菜单均绑定行。

PARITY module.zig zig.runtime-installations zig.runtime-installations.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 取消编辑不写偏好，明确选择的失联路径不被默认值覆盖。跨进程两份候选只重新执行修改的一份。

## ZIG2

[独立前审](../../../../reviews/language-runtime/zig-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Zig/index.ts)

PARITY module.zig ZIG2 ZIG2.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实际 zig version 回读 0.17.1 和 0.18.0-dev.2034+ae71867f6。项目进程也分别报告完整版本，包含开发编号和构建标识。

PARITY module.zig ZIG2 ZIG2.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 稳定版与开发版不能通过相同前缀互相替代，完整开发身份用于项目程序和目录。无关包和不可信链接不成为有效版本。

## ZIG3

[独立前审](../../../../reviews/language-runtime/zig-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Zig/aside.vue)

PARITY module.zig ZIG3 ZIG3.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 稳定版与开发版分别回读 zig version、工作目录和保持前台的 sleep PID。冷开可从侧栏启停，托盘与具名组另用受控监听项目验证。

PARITY module.zig ZIG3 ZIG3.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 独立停止与重启不影响兄弟项目。应用退出后确认两个进程回收，重新打开不会直接把旧 PID 视为运行。

## ZIG4

[独立前审](../../../../reviews/language-runtime/zig-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Zig/index.ts)

PARITY module.zig ZIG4 ZIG4.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 使用原行 URL 在实窗安装官方 0.17.1，验证归档 SHA256、展平结果和 zig version 后离线移除。开发版保留 URL 和完整标识。

PARITY module.zig ZIG4 ZIG4.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 更新进度按目标版本独立。损坏或被替换的受管目录不能借同名前缀删除另一版本，未通过所有权校验的链接不可用。

## ZIG5

[独立前审](../../../../reviews/language-runtime/zig-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Zig/index.ts)

PARITY module.zig ZIG5 ZIG5.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 版本窗口从 Static 切换 Homebrew 和 MacPorts，保留 Zig 官方下载入口。受控查询核对 zig 与版本化公式，Port 只按精确 zig 处理。

PARITY module.zig ZIG5 ZIG5.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无关端口和名称接近的包不能混入结果。独立来源的失败不会清除可用的另一表，也不将系统安装标为受管。

## zig.project-file-bindings

[独立前审](../../../../reviews/language-runtime/shared-files-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Zig/Index.vue)

PARITY module.zig zig.project-file-bindings zig.project-file-bindings.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Zig 的两个项目分别绑定目录。配置从 First 切到 Second，只在第一项工程的 second.ini 读到 active=1。环境显示项目 0 的 .flyenv，自定义 Audit 确认清空后为零字节。

PARITY module.zig zig.project-file-bindings zig.project-file-bindings.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Zig 取消清空时仍读到 project 0 audit.log。另一项目的配置和日志、当前 stderr、外部文件及登记列表均未变化。外改冲突未被覆盖，轮转后的旧文件保留截断后追加的行。

## language.static-invalid-archive-retry

[独立前审](../../../../reviews/language-runtime/cache-state-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/Base/index.ts)

PARITY module.zig language.static-invalid-archive-retry language.static-invalid-archive-retry.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在受控 TCP 请求抵达时旧包已删除，状态为 Downloading，进度待定。分段返回 4 字节中的 1 字节后快照为 25%，余下成功才替换缓存和目标。

PARITY module.zig language.static-invalid-archive-retry language.static-invalid-archive-retry.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 同一请求改回坏包后终态为 Error，未出现第二次连接、发布目录或暂存物。真实坏包回退中取消不重试。未知总量保留字节显示，清掉旧包 100%。
