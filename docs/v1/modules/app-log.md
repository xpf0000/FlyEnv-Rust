# 应用日志

2026-12-31 应用日志抽屉沿用[公共查找与刷新](../evidence/macos/file-tools-and-panels.md)。替换日志后刷新只匹配当前内容，清空仍要确认正在查看的文件。

固定原版 `src/render/components/AppLog/{btn,log}.vue`、`store.ts` 与 `src/fork/Fn.ts`。标题栏打开右侧日志抽屉，可读之前的事件、跟随末尾、保留手工滚动的位置、清空当前日志和打开其位置。[前审](../reviews/app-log-pre.md)

正常应用通过 Rust 的单一私有日志记录标准服务动作。调用者不能指定目标路径；记录仅包含模块、动作、结果、PID 与固定错误码。文件保持私有权限。后台日志故障保留原业务结果。读取支持历史内容与增量，受管清空后的代次跨窗口和进程生效，轮转期间已打开旧文件的写者重新验证磁盘身份。

macOS AppKit 以真实 Redis 的启动/停止、外部 CLI 的 PID 核对、正常窗口重开和原版同数据重拍验收。签名集成包的应用日志抽屉已在 Finder 选中包含实际 Nginx 启动记录的私有 `app.log`。标准服务之外的原版专属事件以及窄窗的长行换行仍待验。[运行证据](../evidence/macos/app-log.md) · [独立后审](../reviews/app-log-post.md)
