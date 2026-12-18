# macOS 旧版软件版本偏好后审

审查使用原版 `c39c72d`、生产桥接及独立资料目录。LVER01–03 分别复看扫描目录、保存选择、备注及 AppKit 入口。

| 复核 | 发现与实测 |
| --- | --- |
| `legacy_versions_post` · LVER01 | 早期用正式 provider 探测尚未写入的目录。即使共享列表仍显示未扫描，Nginx provider 也已保存授权表，实际 `nginx.check` 可以执行后来被拒的路径。已改为先落盘确认过的规范目录、再请求普通安装列表。注册表在实际目录提交后更新列表输入。 |
| `legacy_versions_recheck` · LVER01 | 在生产 `AppContext` 复验两个目录链接换目标场景。确认前换目标时磁盘偏好为空，`nginx.check` 仍返回 `selection`。探测期间换目标时，程序仅扫描已保存的规范目录。强制父目录写入失败时没有探测标记，服务权限仍未获得。 |
| `legacy_versions_post` · LVER01 | 独立复现 Consul 本地自动选择用旧信号覆盖导入结果。现从串行更新所读的磁盘偏好核对扫描目录和扫描前的选择。独立复验初始空白应选首项、选择第二项后旧扫描无写入、修改目录后旧扫描无写入，以及并发更新备注后可保留备注并完成首项选择。 |
| `legacy_versions_post` · LVER01/LVER02 | 已确认 Java 8 的 `1.8.0` 能映射回原路径的实际完整版本，目录对话框读旧值时编辑被拒绝，重读后保留原生导入新增目录。MySQL/MariaDB 仅映射原版 fork 探测的同安装守护进程，Apache 建立实际包装目标校验以区分同版本的其他安装。 |
| `legacy_versions_recheck` · LVER01/LVER02 | 原先 Apple `apachectl` 的有效选择及备注被跳过。修复后独立复跑 Apple 2.4.59、Homebrew 2.4.66 和两个目标匹配回归，均通过。两套真实导入重开后保留选择和备注，服务保持停止。实际桥接拒绝错误版本和自定义脚本的推断。MacPorts 暂无可跑安装。 |
| `legacy_versions_recheck` · LVER01/LVER02 | 独立复跑固定原版 Electron 存储和生产 Rust 桥接。使用两份真实 arm64 Nginx 1.27.5，按精确安装身份保存第二份路径、两条备注、重新扫描与重开均通过。原版文件指纹保持不变，服务始终停止。 |
| `legacy_versions_native` · LVER03 | 1200×800 和 800×640 的开发宿主正常打开和取消导入窗口，前台为 `com.apple.loginwindow` 时系统选择器返回 18。进程内图仅复核表单与按钮。待解锁后从 AppKit 选择并确认两个文件，再重开核对；签名包执行另验。 |
| `legacy_versions_visual_live` · LVER03 | 解锁后实际 WindowServer 截图可见 AppKit 窗口按钮与阴影。独立复核九张图，1200×800 及 800×640 两种窗口的来源、预览和结果无遮挡。实际 Open 完成四次，取消时目标与源都保持原字节。确认后的服务表及重开均选中第二份真实同版本安装，备注和停止状态保留。被跳过的行未在本轮拍摄。 |

[实际命令和结果](../evidence/macos/legacy-versions/README.md) · [工作包](../modules/legacy-data.md)
