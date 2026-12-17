# llama.cpp 0.2.11 · macOS arm64

与原版 FlyEnv c39c72d 的 [LCP01–32](../modules/llamacpp-plugin.md) 对照。运行时、模型、许可、进程和配置均使用临时数据根。运行时使用本机已有的 arm64 llama-server 主程序，模型使用 ggml-org/models 的 tinyllamas/stories260K.gguf，SHA-256 为 270cba1bd5109f42d03350f60406024560464db173c0e387d91f0426d3bd256d。

## 生产路径验收

- [Rust 实测](llamacpp-plugin/backend.log) 41 项通过。包含真实 Hugging Face 模型下载和摘要校验、实际 HTTP /health、/props、/v1/models、带鉴权换模型和进程退出。确认被占端口保留旧 PID、模型启动失败后恢复旧快照、过期观察和过期模型切换被拒绝、恢复后按已验身份停止并卸载运行时，以及日志中无临时密钥。
- [插件市场实测](llamacpp-plugin/market.log) 从回环测试 registry 下载真实 0.2.11 官方归档，校验上游 SHA-256 和包内入口。使用测试许可验证许可缺失拒绝安装、正式注册、读取服务状态、保存配置、停用、重新启用、同版本重装、卸载与保留独立业务数据。
- [AppKit 正常窗口](llamacpp-plugin/window.log) 在英文浅色 1200×800 和中文深色 900×800 各完成四段交互。侧栏进入、弹层、模型页、配置模型、设为服务模型、启动真实服务、读取健康端点、打开日志、停止和再次进入服务页均通过。[截图](llamacpp-plugin/shots/)
- AppKit 窗口的插件启用状态和官方 manifest 由夹具预置。Rust 市场测试另覆盖真实包的启用状态创建。窗口隔离出站网络，服务仅绑定回环。模型页的独立可控桥 AppKit 夹具另覆盖库展开、标记、取消、部分登记重试和分页。
- 设置控制器使用 node --experimental-transform-types --test plugins/llama-cpp/render/settings/controller.test.mjs，四项通过。覆盖离页保存失败及放弃、编辑其他模型时保留服务模型、预检失败和保存后启动失败，以及预检期间换模型后只保留保存结果。

## 复现

在仓库根使用 rustup stable、Node 24 和 NSH。先给环境变量指定实测已知的原生 llama-server 和固定官方包路径。AppKit 脚本另接收上述 GGUF 文件并校验摘要。

~~~sh
export FLYENV_LLAMA_TEST_BIN=/path/to/native/llama-server
export FLYENV_TEST_LLAMA_ARCHIVE=../FlyEnv/dist/plugins-release/llama-cpp-0.2.11.flyenv-plugin
cargo test --locked --offline -p flyenv-llama-cpp -- --include-ignored --test-threads=1
cargo test --locked --offline -p flyenv-application --lib approved_llama_package_and_host_lifecycle -- --ignored --nocapture
python3 -B tests/ui/verify-llama-plugin.py --runtime "$FLYENV_LLAMA_TEST_BIN" \
  --model /path/to/stories260K.gguf --screenshots-dir "$(mktemp -d)"
~~~

[正常版本页后来通过了官方运行时冷装及双版本切换](llama-runtime/README.md)。仍待实际 Finder 选中与剪贴板、真实投影及模板、全部中英同态及 800 点交互、既有用户数据导入和不同版本更新。原版 [37 组双语截图](original/llamacpp-plugin/README.md) 使用合成模型与状态。当前实窗截图采用真实小模型进行行为确认，完整视觉复核需以同数据对照。

## 定向公共回归

共享下载 7 项通过，归档 7 项通过，有一项需官方 Go 包的跨模块用例按前置条件跳过。硬件容量解析 1 项通过。架构实际注册、wire、迁移清单及 TypeScript 通过。设置竞态修复后重跑同一组 Rust 41 项和 Node 控制器四项。两个视口的 [视觉调整复拍](llamacpp-plugin/visual-recheck/) 和[实窗日志](llamacpp-plugin/window-recheck.log)已归档。
