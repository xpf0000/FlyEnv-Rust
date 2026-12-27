# 站点添加与编辑抽屉对照

macOS arm64，1200 × 800 逻辑像素，英文浅色，原版 c39c72df，Rust 修订起点 39ecc117。左列为固定提交的 Vue 组件，右列为正式 Site 入口。点击图片查看原始窗口。比较右侧 500 px 抽屉，左侧背景是各自应用外壳。

| 原版 | Native Shell |
| --- | --- |
| ![原版添加](original-add.png) | ![添加](native-add.png) |
| ![原版编辑](original-edit.png) | ![编辑](native-edit.png) |
| ![原版高级端口和证书](original-ports.png) | ![高级端口和证书](native-ports.png) |
| ![原版重写和反代](original-rewrite.png) | ![重写和反代](native-rewrite.png) |

此处保留 815f8b58 阶段的表单配对。后续已补齐可编辑重写、36 份模板、按 ID 的交换文件和外部修改检测。当前实现与对照见[主界面抽屉](../hosts-main/README.md)、[MAIN28–30](../hosts-main/workflows.md) 和 [PANEL01、05](../hosts-main/panels.md)。

## 同状态复查

- 顶栏高 55，内容边距 12，第一组 y≈67–505，PHP 卡片 y≈571–643，端口卡片从 y≈710 开始。编辑使用相同私有站点数据、长目录、改名、别名和自定义端口。原版添加使用固定 8 位 fixture 和 8.7 PHP 版本输入，正式入口使用随机名和本机扫描结果。字体栅格、悬停和焦点、系统圆角及图标有细微差异。
- 在高级端口处对齐 Apache 输入框，SSL 卡片从 y≈266 开始。FrankenPHP HTTPS 缺省时原版表单回填 443，当前登记沿用 Caddy 的 0。未为截图改变端口或开通服务。
- 滚到底部检查模板、目录、打开菜单、200 高预览框及反向代理。原版截图保留 Vue 组件，隔离 Monaco、文件和监听。Native 当前仅允许受支持的预设，保留清除操作。打开仅查找私有根 vhost/rewrite 下已有的同名 conf，缺失会报错。没有用任意配置执行取代预览。自动证书使用现有根证书路径和信任查询，不自动改变系统信任。
- 子站按一级目录生成，跳过链接、非法名称及已登记站点。三站限额按整批计算。手工证书不能直接用于子域，要求独立证书的 HTTPS 批量登记会被证书检查拒绝，父站也不会落盘。自动签发与手工证书组合、深色、窄窗、中英文全状态、Windows 和 Linux 均未完成同态复查。

## 复现

在仓库根执行，使用本机受控的服务二进制及空闲端口。原版渲染脚本从固定提交导出临时目录。两边均保留完整截图。

```sh
D=$(mktemp -d)
python3 tests/ui/verify-host-sites.py --nginx /opt/homebrew/bin/nginx --httpd /opt/homebrew/bin/httpd --openssl /opt/homebrew/bin/openssl --screenshots-dir "$D" --original-fixture "$D/rows.json"
python3 tests/parity/verify-original-renderer.py --views apache-hosts --apache-host-fixture "$D/rows.json" --screenshots-dir "$D/original"
nsh test tests/ui/SiteEditor.test.tsx --target macos
cargo test --locked --offline -p flyenv-hosts -- --include-ignored --test-threads=1
```

本次实测 Nginx HTTP 64319、64320，TLS 64321，Apache HTTP 64322、TLS 64323。已验改名、别名、共享目录、证书校验、删除和进程回收。NSH 编辑器探针验证 URL 端口、联动保存、显式覆盖、SSL 切换、添加代理。Rust 串行 41 项通过，曾遇并行租约释放时序失败。TypeScript、Clippy、架构检查和协议自检通过。ohmyrust 有 5 条警告。全局迁移检查报 ConfigActionsReview 探针变化，目标门禁缺少 module.hosts.json 验收索引。
