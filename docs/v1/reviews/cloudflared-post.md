# Cloudflared 客户端后审

cfd_post 对照 CFP01–04 审查。已按反馈使用 versionLabelOnly，未安装显示 No Data，重新进入服务页触发缓存扫描且不引导跳页。确认本机 [9 张状态](../evidence/macos/cloudflared.md)。Static 按安装路径引用计数保护，Homebrew 已租用时关闭行操作。已先发出的包管理器任务仍可能与后续租用并发，不宣称该路径全覆盖。

cfd_visual 独立复核双语图，发现侧栏宽图裁切。contain 修正后两种宽度已复看，云朵完整。Static 的第二弹性列保留给传输进度，原版在 900 也省略包名，按真实 index.ts:51 改小写 cloudflared 并重新跑两种语言。字重与阴影仍有差别，双行环境标记、Homebrew 内容、强删对照尚缺。

## CFT1–3 隧道管理

- cft_backend_post 按 CFP07–15 复核。规则保存成功、重启失败的 savedRestart 现会报错、关闭表单并刷新，避免再次使用旧 revision。旧记录缺名时从 API 令牌恢复名称。启动时限从进入 run 计，账户排队和远端同步共用 360 秒期限，给进程早退检查预留 2 秒。已完成远端写入保留，未接真账户。已保存的凭据不回传，ApiToken 点击由 Rust 写剪贴板，远端运行令牌每次取新，不持久保存。
- 补上 Homebrew 两种先后顺序。借用前通过协调器检查变更，持有直到监管确认进程结束，普通变更及升级目标解析均检查客户端路径。只按受影响的安装范围互斥。未对真实 Cellar 执行变更。宿主 30 秒返回 shutdown_unknown 时界面最多再观察一次，正常停止失败仍保持窗口。监管确认自有进程组，脱离组的后代未验。
- cft_visual 核对双语 16 张图，去掉主栏多余的 12 点上距，日志切换 drawer 呈现及遮罩，悬停离开延迟关闭，侧栏全成功才提示。再跑双语并增加规则写盘图，见[证据](../evidence/macos/cloudflare-tunnel.md)。按原版 Aside/Index.vue 358 实际 typeFlag 顺序显示，不按夹具顺序改导航。有效客户端、真实区域和运行状态同态图仍缺。旧 localForage 包装的迁入、真实托盘与用户授权下远端联调未验。
