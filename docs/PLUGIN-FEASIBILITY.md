# 动态插件可行性

原版清单（../FlyEnv/src/shared/plugin/PluginManifest.ts）允许插件声明导航项、渲染和 fork 入口、平台限制、MCP 和 runtime。PluginWorkerRegistry 根据数据根、安装代次与 worker 生命周期调度独立后台任务。现有 Vue 页面和 Node worker 都需要迁移。

| 要解决的问题 | 0.8.1 的证据和应用侧工作 |
|---|---|
| 主程序发布后安装 TSX | 官方提供签名 .nshpkg 格式、信任根、撤销、最低运行时和 build 号。本机从独立 TSX 项目生成包并验签。主应用需要增加包发现、下载、原子切换和入口注册 |
| 原生 UI | 包保存 QuickJS 字节码、样式和资源。宿主将包挂载到独立引擎/视图后由 AppKit 等 backend 渲染。普通代码里的动态 import 仍由构建器解析，无法作为任意插件安装入口 |
| 公共组件 | 纯 TSX 控件可以随版本化 SDK 和插件一起打包。宿主也可以注册稳定的 nshm 组件。跨 VM 的 TSX 模块与 signals 需要显式传值 |
| Rust Host API | 通过宿主事先注册的模块或受控 host.call 使用。必须由宿主按插件身份和能力检查每个操作。PoC 当前 request 只用于受信任的应用界面 |
| 共享终端、下载器、Editor | 编辑器由宿主注册语法。终端或下载需给插件专属句柄、目录和操作白名单。不能把完整宿主桥授权给第三方插件 |
| 独立后台逻辑 | TSX 可以有自身状态，持续运行的任务需要宿主托管生命周期。原系统的独立 Node worker、原生 ABI 及任意系统权限没有直接等价物 |
| 独立下发 Rust | 本 PoC 的 nshm 经 Cargo 链接进 runner。安装有新 Rust 代码的 nshm 需要重新构建宿主。框架签名包分发不提供第三方 Rust 动态库隔离 |
| 更新和卸载 | 建议按清单 ID、API 版本、build 和 SHA 管理独立目录，准备新代次、验签、挂载成功再切换。卸载先取消后台任务和收回句柄，再卸载视图、删除版本目录。用户数据清理单独确认 |

在项目根目录执行 `sh docs/evidence/plugin-signature.sh` 可重新生成临时密钥和样例包。实际日志为 docs/evidence/plugin-signature.txt。受信根验证成功，错误的根被拒绝。未实现插件商店、主程序内热装或真实第三方插件沙箱；这些项目仍需独立验收。

源码入口为 longbridge/nsh v0.8.1 的 crates/nsh-package/src/trust.rs、package.rs 与 crates/nsh-cli/src/rust_app.rs。[签名包](https://nsh.dev/docs/signed-packages.md) · [宿主能力](https://nsh.dev/docs/sandbox-and-capabilities.md) · [原生模块](https://nsh.dev/docs/nshm.md)
