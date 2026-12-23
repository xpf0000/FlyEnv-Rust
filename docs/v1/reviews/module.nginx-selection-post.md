# Nginx 选版增量后审

独立复核 post-nginx-independent，原版 c39c72df，Rust 5f8e2a03 后的 Store.ts 和 VersionProvider.ts。沿用 module.nginx-pre.md 的 NG02 边界。

## 旧签名影响

核对普通扫描和静态操作后的刷新均经 discoverAndSelect。偏好读取失败、外部偏好刷新以及同模块 BrewUpdates 的 refreshing 阶段仍直接调用公共控制器。查 CatalogOperations.change 的普通包行任务及 Updates 的完成回调，确认两条刷新路径。新增偏好写入不改变命令构造、收据、归档重试与保留、端口查询、服务停启顺序、组绑定或启动失败上报。核实 selection-static-log 三段窗口两个版本各自保留缓存字节和 inode，selection-system 系统只读查询 nginx 1.28.0 未安装，selection-pty 隔离命令通过，select-arch 边界通过。未执行系统包增删。

仅更新 module.nginx-post.md 的 cache-hit、cache-retain、cache-retry、install、port、group、group-selection、switch、log-prepare 和 version-static-post.md 的 version.static-table 摘要。python3 scripts/check-migration.py 通过。保留原审平台及视觉范围。

## nginx.goal.selection

原版 Module.resetCurrentVersion 要求当前版本和路径同时相符，否则取首个启用且有版本的安装，applyInstalledVersions 按 updateCurrent 决定是否保存。choice-red 在失效路径 gone 上失败。choice-owner 验证改后选择 9.10.0、窗口内改为 9.8.0 后选择 9.9.0、重启后未变的 9.9.0 保持且无写入。table-owner 覆盖同版本不同路径、备注和移除目录。独立运行 node --experimental-transform-types tests/architecture/nginx-selection.mjs 通过，含空表、异常、失效与并发写入。

冷启动反例仍待解决。复用上述测试的桥接夹具，在首次导入 Store 前给磁盘偏好 selected 赋 /b/nginx，模拟该路径原为 1.27，首次返回 /a 的 1.28 和 /b 的 1.26。执行 loadProfile 并等待写队列后，实测选择和磁盘均为 /b/nginx，写入次数为零。现有偏好只记 bin，重启丢失原版本，无法按原版回退到 /a。choice-owner 关闭期间更新的是未选路径。需补已选路径跨重启改版及旧偏好兼容验证，暂不签此项。

## c72ce3a0 后的身份持久化复审

上节反例在已保存身份的场景解决。检查 Nginx 的 versionProfile 空参数只读操作、Wire.ts 和 contract.json。Rust 用扫描表生成 bin、installDir、version，读取时过滤不对应 selected 的身份。原来 get 和 saveChecked 仍传三字段。变更备注或目录时保留当前身份，服务启动仍须通过已扫描路径和执行文件校验。identity-wire 匹配 82 个类型与 606 个方法，identity-check2 的非法参数测试及 nginx_mcp_versions 通过，identity-arch 拒绝依赖和导入反例。

复跑 nginx-selection.mjs 通过。沿用上节冷启动夹具分别从两个新进程加载。含 /b 1.27 身份时，1.26 不再匹配，实测改选 /a 1.28，磁盘写入一次。原有三字段文件无历史版本，仍按有效 bin 保留 /b，零写入。遵循原版仅失效时保存的边界，存量文件在明确选版或回退前无法判断离线同址换版，开发手册已记录。downgrade-red 第三次开窗等待新选择超时，downgrade-green 通过。identity-same 四次开窗确认关闭期间从 9.9.0 降至 9.7.0 后回退 9.11.0，再将首项同址更新到 9.12.0，身份随之更新。

module.rs 只增只读操作，Store 未改组启动绑定、停止检查和失败提示。原后审仅复签 clear-log、group、group-selection、log-prepare、mcp、mime、port、read-log、restore、save、switch 共 11 项。python3 scripts/check-migration.py 通过。

## nginx.goal.notes

核对 c39c72df 的 ServiceManager/index.vue 路径点击与备注事件、现有 Note.tsx 和 c72ce3a0 的 macOS 驱动。notes-native3 的单击未进入编辑，原生双击后输入中文，失焦时磁盘对应 bin 收到该值。nginx-finder2 以唯一临时目录标题匹配 Finder 窗口，未匹配 document 属性。identity-table 经笔按钮与 Enter 保存第一份安装的备注，第二份同版异路径用 Esc 取消，重开核对第一份备注和第二份选中状态。窄窗截图可见选中行和无效路径，未展示备注列。未据此判定整页视觉一致。

## a6faa02d 绑定复核

逐条核对 selection.md 和 service.json 的四条双向断言。identity-sources-log 对应 verify-package-sources.py 读取旧三字段偏好，浏览 Brew 与 MacPorts 再切回版本页，文件内容与原始序列化文本相同。identity-table 两次实窗通过。认可上述两项 macOS arm64 行为，保留无历史身份及 Finder 标题匹配的边界。

PARITY module.nginx nginx.goal.notes post-nginx-independent APPROVED 81c689af09d7c54f16bd27d6f6c6f6f33165926c120218c284ae623533a7d4ea

PARITY module.nginx nginx.goal.selection post-nginx-independent APPROVED 22739050d2af27e7f96a4372aed27d3bd0dbbaa48bac844ba9e0c69e5bedd898
