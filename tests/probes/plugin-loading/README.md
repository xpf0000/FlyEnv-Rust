# macOS 插件生命周期最小实验

在仓库根运行 `python3 tests/probes/plugin-loading/run.py`。使用 macOS arm64、NSH 0.8.1、Swift、Rust stable、Python 3、系统 bsdtar、已缓存的 Cargo 依赖和 macOS 辅助功能权限。只执行仓库自带的可信样例。脚本启动私有回环 HTTP 服务，退出后回收进程、临时包和构建目录。

## 实现与原版对照

以 FlyEnv c39c72d 的 plugins/README.md、scripts/plugin-builder.ts、src/main/plugins/PluginManager.ts、src/render/core/Plugin.ts、src/fork/PluginLoader.ts 和 scripts/plugin-runtime-smoke.ts 为参考。独立前审要求覆盖真实下载、版本切换、失败恢复和重启。此次只验证原生插件路径，没有改变产品注册表和线上格式。

1. 先打包并启动隔离 AppKit 宿主，确认没有插件入口。再从 plugins/counter 单独构建两版。entry.ts 让 nsh build --release --split 输出页面代码。rustc 生成独立的 arm64 后端。每个 .flyenv-plugin 是 7z 包，根下有 plugin.json、render/index.js、fork/counter.plugin。
2. AXPress 点击 Install 或 Update。宿主启动 manager.rs，从 127.0.0.1 下载，限制 4 MiB、8 秒且禁用重定向。校验由构建端在 HTTP 之外提供的 SHA-256，复用 crates/application/src/plugins/archive.rs 解压，再检查样例清单、版本、平台和入口。后端权限设为 0700。
3. 每个版本安装在 plugins/counter/<version>。前端按摘要注册在 NSH_CHUNK_DIR。宿主通过 NSH 0.8.1 的内部函数 __nsh_import 导入，确认默认导出是函数，再提交 plugins.json。每次点击启动一次对应版本的后端，等待返回后允许变更。卸载会移除状态、安装目录、代码块及界面入口。

## 2026-12-17 实测

macOS 15.0.1 arm64，900×600 原生窗口。共四次 HTTP GET，均收到 200。NSH 报告专用 runner 构建失败，使用了预编译 runner。

| 步骤 | 实测 |
| --- | --- |
| 安装 v1，150922 字节 | PID 76898 显示 Installed 1.0.0，点击得到 First 13 |
| v2 下载内容被截断 | Rust 返回 checksum，旧版再次点击得到 First 15 |
| v2 摘要正确，默认导出无效 | 显示 Invalid page，撤销候选文件，旧版再次点击得到 First 17 |
| 更新为正常 v2，150927 字节 | 同一 PID 得到 Second 16，仅余新版目录和代码块 |
| 重启 | PID 76964 无需重新下载即可得到 Second 16 |
| 卸载并再次重启 | 状态文件、插件目录和代码块已删除，窗口显示 Not installed，没有计数器入口 |

两个版本的 .plugin 均通过 codesign --verify，Signature=adhoc，仅观察到 com.apple.provenance。未手动签名、公证或修改隔离属性。宿主程序、bundle.nshc 和管理器的联合 SHA-256 在此次运行前后均为 6797168a6d6391f1e2b79d2dff00cf19d9258c9d33d1ef3d4f6d590b436d771a。临时路径影响跨次构建的哈希。

独立后审指出样例预授权两个固定后端路径，未验证任意新插件。摘要用于下载完整性，重启没有复核已安装文件。正式接入前仍需处理准备期间被强制退出、卸载中途删除失败、来源认证和第三方隔离。回环下载结果不能推断公网下载或带隔离属性的文件可无提示执行。

## 迁移后的快捷命令

在仓库根执行 `python3 -B tests/probes/plugin-loading/run.py command-shortcuts`。当前窗口为 1200×800。共享的下载器、7z 校验、两次错误更新、版本切换和卸载流程与计数器一致。快捷命令另外验证创建文件夹、保存多行命令、更新后编辑、重启读回和卸载重装。详见[实测及限制](../../../docs/v1/evidence/macos/command-shortcuts.md#独立插件包)。
