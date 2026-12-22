# RustFS macOS 正常入口验收

以下是历史记录。2026-12-22 的[增量验证](rustfs-delta.md)已补冷安装、两版共卷、控制台、启动组、Tray 和 MCP，最新状态见[目标报告](../../modules/rustfs.md)。

macOS arm64。英文浅色 1200×800，简体中文深色 900×800。两份官方 ZIP 均经过正常 Static 安装和确认卸载，独立后审核对原版五页和正式 AppKit 的实际控件。 [原版窗口](original/rustfs/README.md) · [命令结果](rustfs/appkit-results.txt) · [独立后审](../../reviews/rustfs-post.md)

| 版本 | 官方缓存 SHA-256 | 英文启动 → 配置重启 → 中文重开 | API / Console |
| --- | --- | --- | --- |
| 1.0.7 | `4b8c7cf06c9b1c640bf48efdb92f0ab6857cac2836f591f3642c81d2d2f0813f` | 37729 → 37803 → 37913 | 61060 / 61061 |
| 1.1.0-preview.1 | `4f216c440bf1524f89ca0383723cdef78a8dbbc27fc843941194abb45c6b68a0` | 37324 → 37390 → 37504 | 59360 / 59361 |

- 空目录首次进入 Static，可切换七列 Service、无安装的空 Code、20 项 Common 和两条独立日志。原版没有 Load Default 动作。Common 输入立即点保存时保留注释和未知键中的等号，模式随重开恢复。 [英文空表](rustfs/en-rustfs-empty-service.png) · [中文空配置](rustfs/zh-rustfs-seed-config.png) · [中文 Common](rustfs/1.0.7/zh-rustfs-config-common.png)
- 两份官方包在真实运行时分别绑定 API 和 Console，归属于同一计划 PID。启动前占用 Console 的测试失败无附带 API 监听，释放后重试成功。执行实际 S3 签名创建私有桶、写入和读取对象，匿名和错误认证为 403。运行参数为原版修复的 `server .`，cwd 是该安装所选的数据卷。含空格、中文和单引号的私有卷与安装相对凭据路径通过真实运行。 [端口占用](rustfs/1.0.7/en-rustfs-port-conflict.png) · [预览版运行](rustfs/1.1.0-preview.1/en-rustfs-service-running.png)
- AppKit 点击运行中的绿地球，Console 真实导航请求返回 302，随后得到 RustFS HTML 200。保存 `RUSTFS_CONSOLE_ENABLE=false` 后运行代次更换，Console 停止，S3 及对象继续工作，绿地球给出关闭提示。运行时保存和明确停止后确认实际端口回收。 [Console 提示](rustfs/1.0.7/en-rustfs-console-tooltip.png) · [Console 关闭提示](rustfs/1.0.7/en-rustfs-console-disabled.png)
- 中文重开按同一卷路径读取完全相同的 S3 对象。两路标准输出文件各自保留。正常 Static 中二步确认运行态卸载，经确认后确切实例停止、受管二进制目录移除，保存的配置、卷、对象及两路日志保留。 [预览版中文卸载](rustfs/1.1.0-preview.1/zh-rustfs-uninstall-running.png)
- 独立后审复现 1.1.0-preview.1 使用 TLS 时过早报就绪。现在匿名 HTTPS 健康检查复用已核实归属的连接，两份官方包均在返回 Running 时给出真实的 200。两版都验证了原版省略主机的 IPv6 通配语义以及 `[::1]:0` 的动态独立 API、Console 端口。无效 TLS 目录会实际失败，允许时恢复原进程版本及对象。 [真实后端复核](../../reviews/rustfs-post.md)
- 预览版官方包在大量单成员解包时响应取消，暂存、收据及安装目录未发布，既有文件保留。使用同一个已核归档重试发布再卸载成功。 [上游资产与取消](rustfs-upstream.md#大归档安装取消)

侧栏真实显示原有宽形 SVG，停止和运行颜色各自保留。数据标签英中与原版的起点分别相差 0.5 点和 0 点，Common 恢复固定 24 点的底部留白。底栏按钮各组同原 Vue 顺序和连边，NSH 与原版的分隔线颜色、阴影和字缘略有差异。 [像素记录](rustfs/native-final-paired.log)

普通开发窗口的自选卷由持久化夹具进入后端。随后用独立解包的本地预检应用两轮实点系统选择器，分别选择两个不同安装的实际目录，三次取消保留原配置，重开恢复。同一操作的首轮 AX 面板识别超时，两个复跑均退出 0。浏览器标签、AppKit 无缓存冷装、Intel 运行、显式 mTLS、两版共用卷迁移、旧版数据副本、托盘和 MCP 消费者继续验证。 [实际系统面板](release-preflight-c1132eb.md)

复核 Intel 官方预览归档时，发行元数据能解析到同一 asset，单字节区间返回 206。整包与分段补下载均遇到连接超时，临时片段已回收。本轮没有产生新的完整 Intel 归档或执行记录。ARM 稳定版首次 AppKit 冷安装在旧观察期限内仍下载。随后在新的私有数据根经生产 Rust provider 读取官方目录，无缓存下载 100,487,074 字节并校验官方 SHA-256，653 秒完成安装。二进制实际报告 1.0.7，并通过精确受管卸载。独立 AppKit 冷安装脚本已改用实收字节和较长观察期限。 [后端冷装摘录](rustfs/cold-stable-arm64.txt)

```sh
python3 -B tests/ui/verify-rustfs.py --archive-dir OFFICIAL_ARCHIVE_DIR --screenshots-dir OUTPUT
FLYENV_RUSTFS_PREVIEW_ZIP=PREVIEW_ARCHIVE cargo +stable test --offline --locked \
  -p flyenv-rustfs --test live_release -- --ignored --nocapture
```
