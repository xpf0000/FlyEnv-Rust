# Unix hosts writer 独立后审

审查人 visual。macOS arm64，对照原版 `c39c72d` 与集成 `fd68e33`。这次只在测试进程间传递请求，所有实际替换与清理都发生在新建私有目录的 `hosts-fixture`。未使用原版特权 Helper 的端点或凭据，也未写系统 hosts、刷新系统 DNS 或启动新的 AppKit 窗口。

- **身份与票据**。生产端点、目标路径及协议版本固定，检查 socket/目录的身份权限、系统提供的对端 UID、数据根与授权回执。普通确认票只送到准备时的同一连接。Rust 单次消费票据，检查 90 秒期限、文件 dev/inode/SHA，sync 还重读站点。受控对端在发布锁内复查 deadline、票号、输入与输出摘要。不可确定的提交返回 `hostsUnknown`，没有自动重发手动确认。
- **原版与视觉**。固定源码的 `verify-original-unix-hosts.cjs` 在内存对端复跑 macOS 与 Linux 调用分支，包括取消、队列、DNS 错误、保存失败和并发草稿；Go 1.26.11 在私有文件的 13 个顶层测试通过。复看已保存的 2400×1600 普通窗口截屏：右侧抽屉显示未授权原因、路径、三个标签、可选的站点行和刷新，未显示写按钮。[原版前审](unix-helper-hosts-writer-pre.md) · [正常窗口](../evidence/macos/unix-hosts-writer-unavailable.png)
- **关停的阻塞项**。进入关闭后，新请求停止受理，已派发操作在同一 owner 中完成。`fd68e33` 在读取文件前取走且丢弃清理记录，因此暂时读不到文件后再次关闭会报告成功。关停分支对需要修改的快照收到 `unchanged` 也会报告成功。已发布但回执丢失时，重试没有检查实际结果或处理剩余的 macOS 刷新。这三种普通用户故障分别由独立夹具复现。

正式签名适配端及系统安装授权、真实 resolver、旧版自动同步开关、Linux 内核对端与 Windows 未由本次实测覆盖。[受限宿主和部署范围](../modules/unix-hosts-writer.md)
