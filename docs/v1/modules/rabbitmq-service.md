# RabbitMQ 已安装服务验收

固定原版从 Cache and Queue 打开 RabbitMQ。Service、Version、Config 与 Log 由同一选择联动。旧 Config 记录 launcher 环境，初次生成管理插件与按主版本持久化目录。正式配置必须保留旧文件的可读和修改行为，启动只加载明确支持的环境赋值。管理页 URL 取当前经验证的 HTTP 监听。现有持久队列不能因进程朝代变化丢失。

首个实现使用单独的普通权限回环 EPMD、BEAM 分布监听、AMQP 和管理端口。版本来自同一安装根的 rabbitmqctl；复用已有版本缓存及安装偏好。生命周期同时追踪实际 BEAM PID 和专有 EPMD，应用退出先确认 broker 回收再释放 EPMD。高端口争用会保留原服务，迟发失败从已验证的私有计划恢复。不同主版本各有其持久目录，未验证的数据格式变化或降级拒绝自动复用。

真实验收在私有目录创建耐久队列并发布一条持久消息，关停和重开后读回。每个监听须归属当前生成的本地进程，现有系统 EPMD 的 PID 与端口保持。预留 Windows 的专属已验证 PID/创建时间/进程树、软件源安装、静态归档、Podman 与 MCP 独立条目，已安装行为不据此判为跨平台通过。

[原版与真实 broker 预审](../reviews/rabbitmq-service-pre.md)

macOS arm64 的应用路由和正常 AppKit 页面已用 RabbitMQ 4.3.5 验证。不同端口冲突均保留旧运行实例，候选启动失败后恢复同节点，并在应用重开后取回持久消息。MacPorts 本地目录可列出 3.11.15，其二进制未安装。[实测命令、PID 与窗口截图](../evidence/macos/rabbitmq-service.md)
