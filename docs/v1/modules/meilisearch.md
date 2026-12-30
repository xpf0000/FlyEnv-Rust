# Meilisearch

搜索引擎 → Meilisearch 提供服务、版本管理、配置文件和日志。Static 直接复制 macOS 单文件至 `app/meilisearch-V/meilisearch`，按原 `meilisearch-V` 文件名复用缓存。保持私有执行权限。Homebrew 查询 meilisearch，沿用共享终端、来源状态和命令复制。

工作目录按完整 bin 保存，默认路径取主次版本。选择目录不会复制现有数据或重启进程。下次页面启动按该 bin 的记录使用目录，先复核所有权、目录身份和索引版本。已存在的外部偏好可用于显示，写入沿用原生目录授权。MCP 传目标版本和默认目录，不覆盖页面选择。实际启动以 `--config-file-path` 读取受保护的同一份 TOML 快照。启动后观察两秒。HTTP 继续核对受监管监听、版本和认证。TLS 下核对实际监听 PID、内核返回的程序路径及回环绑定，客户端证书只交给用户的客户端。运行时地球按原版重新读配置，保留回环和进程归属校验。TLS 使用 HTTPS 根地址。

原版 `server/meilisearch` 下的主文件和默认模板跨版本共享。首次需要时写主文件、再写默认副本。旧私有索引与已存在的配置不搬迁。常用页六个展开组包含 28 项，随窗口显示 2、3、4 或 5 列，500 ms 同步源码。保存、导入、另存和切页先提交有效的最后一次常用编辑。常用页修改时保留同前缀键、含等号的值及注释。Rust 保留密钥遮蔽和可写字段限制，未知标量可读不可保存，嵌套表不能载入或覆盖。快照和 dump 指令以 TOML 传递，实测两个发行版均忽略只写在该文件中的导入参数。没有额外加 CLI 开关。TLS 保留本地证书与路径限制。两个版本均在私有测试根验证普通 TLS、双向 TLS 的匿名拒绝及客户端认证成功。原版 ssl_auth_path 控件为目录选择器，发行程序使用 CA 文件，本轮实测在源码中填写文件路径。

页面仅显示当前安装的错误日志。MCP 同时列标准输出和错误日志。此前的双版本运行、主密钥和失败恢复见[原实测](../evidence/macos/meilisearch-service.md)与[原后审](../reviews/meilisearch-service-post.md)。

探测失败行保留原版错误提示、备注和更多操作。显式启动组可按路径保留没有版本号的候选。已保存的路径仍在时，启动失败按组内的继续策略处理。未验证的程序不能启动、抢占当前服务或改写环境。配置保存后如需重启，按每次成功写入等 800 毫秒，手动操作与换代会取消旧请求。

[本轮范围和复现](../evidence/macos/search-engines/README.md) · [窗口与系统结果](../evidence/macos/search-engines/meilisearch/checks.md) · [逐项反查](../evidence/macos/search-engines/meilisearch/parity.md)
