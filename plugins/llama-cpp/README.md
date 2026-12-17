# llama.cpp

原版来源为 FlyEnv c39c72d 下的 plugins/llamacpp。本目录包含原生插件的 render、lang、shared 和 Rust fork。正式宿主根据 official.json 核对原版 0.2.11 归档和官方安装来源后启用 macOS arm64 adapter。official.json 保留上游包内原始平台元数据。当前接入使用应用内 Rust 模块和标准服务监管。

运行时目录、模型、设置和日志归各自的数据根所有。更新和停用先撤销插件准入，再清理受管下载与进程。第三方运行时使用官方发布的二进制归档。

[迁移范围](../../docs/v1/modules/llamacpp-plugin.md) · [macOS 实测及复现](../../docs/v1/evidence/macos/llamacpp-plugin.md)
