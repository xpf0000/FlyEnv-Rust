# Nginx 选版增量后审

独立复核 post-nginx-independent，原版 c39c72df，Rust 5f8e2a03 后的 Store.ts 和 VersionProvider.ts。沿用 module.nginx-pre.md 的 NG02 边界。

## 旧签名影响

核对普通扫描和静态操作后的刷新均经 discoverAndSelect。偏好读取失败、外部偏好刷新以及同模块 BrewUpdates 的 refreshing 阶段仍直接调用公共控制器。查 CatalogOperations.change 的普通包行任务及 Updates 的完成回调，确认两条刷新路径。新增偏好写入不改变命令构造、收据、归档重试与保留、端口查询、服务停启顺序、组绑定或启动失败上报。核实 selection-static-log 三段窗口两个版本各自保留缓存字节和 inode，selection-system 系统只读查询 nginx 1.28.0 未安装，selection-pty 隔离命令通过，select-arch 边界通过。未执行系统包增删。

仅更新 module.nginx-post.md 的 cache-hit、cache-retain、cache-retry、install、port、group、group-selection、switch、log-prepare 和 version-static-post.md 的 version.static-table 摘要。python3 scripts/check-migration.py 通过。保留原审平台及视觉范围。

## nginx.goal.selection

原版 Module.resetCurrentVersion 要求当前版本和路径同时相符，否则取首个启用且有版本的安装，applyInstalledVersions 按 updateCurrent 决定是否保存。choice-red 在失效路径 gone 上失败。choice-owner 验证改后选择 9.10.0、窗口内改为 9.8.0 后选择 9.9.0、重启后未变的 9.9.0 保持且无写入。table-owner 覆盖同版本不同路径、备注和移除目录。独立运行 node --experimental-transform-types tests/architecture/nginx-selection.mjs 通过，含空表、异常、失效与并发写入。

冷启动反例仍待解决。复用上述测试的桥接夹具，在首次导入 Store 前给磁盘偏好 selected 赋 /b/nginx，模拟该路径原为 1.27，首次返回 /a 的 1.28 和 /b 的 1.26。执行 loadProfile 并等待写队列后，实测选择和磁盘均为 /b/nginx，写入次数为零。现有偏好只记 bin，重启丢失原版本，无法按原版回退到 /a。choice-owner 关闭期间更新的是未选路径。需补已选路径跨重启改版及旧偏好兼容验证，暂不签此项。
