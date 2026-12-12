# PHP 预编译版前审

独立 reviewer php_static_macos_pre 从原版 c39c72d 盲提，再与[主清单](../modules/php-static.md)核对。PHS1、PHS2 补齐缓存命中重查与共享下载状态。PHS3 补齐两路平均进度和失败隔离，拒绝仅凭 IPC 返回成功。PHS4 明确 CLI/FPM、站点和只读扩展边界，保留路径独立监管。PHS5 补齐删除身份、停服、另报后处理失败。源码调查和归档检查不计为产品验收。

php_static_macos_pre 复核后批准 PHS1–5 开工。原版 fetchVerion-php 增加架构隔离，手动刷新继续使用未过期缓存。区分列表按 FPM 路径标记与新装双文件成功标准。原版无独立取消按钮，沿用 Rust 取消时须证明迟到结果不能发布。
