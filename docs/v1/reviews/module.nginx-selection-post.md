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

PARITY module.nginx nginx.goal.notes post-nginx-independent APPROVED 50ea459769bf1be7fc4ba2be101b10276cc88b432c02ca2eeab25c666183a57f

PARITY module.nginx nginx.goal.selection post-nginx-independent APPROVED b57cc61bbb56ac3fe25a0eeaaae9c69eb1ffa1d9cd0b1ee79cd85fcf9d63e59f

## a271d5ed 扫描与命令复核

逐项核对 commands.md 和 service.json 的六条断言。本次增量为测试，def1b833 至此提交的扫描、别名弹窗和终端配置写入实现未改。范围限 macOS arm64。

- nginx.goal.scan 对照 c39c72df 的 Nginx/index.ts 355–388。原版去重后入队执行 -v。Rust discovery 规范化路径，受限扫描许可内逐项探测并利用缓存。scan-path 的独立进程把搜索目录、链接与 PATH 重叠，四个程序严格检查单一参数，调用各一次，三项按 9.10.0、9.9.0、8.1.0 排序。无效项保留 version 和 nginx/invalid。identity-table 展示诊断且无启动按钮，移除目录保留原文件。沿用起点对可识别程序名称的校验。未将旧版性能测量视为当前端到端耗时。
- nginx.goal.path 对照 ServiceManager/EXT/index.vue 的环境来源与更新入口。scan-path 中两项属于环境，首个命中项独占 in_path。跟踪 Commands.ts 到 command_env.rs，保留原有确认、修订与扫描归属检查。command-ui 与独立复跑均在一次性 HOME、ZDOTDIR 操作，取消时两个配置保持原文，确认后 bash 与 zsh 均解析至同一选定程序，重开后从菜单移除且程序保留。command-api 三项通过，覆盖切换后别名仍指向原程序、越权拒绝和部分写入修复。
- nginx.goal.alias 对照 EXT/alias.vue 与 aliasEdit.vue 按 bin 维护的编辑、取消和删除。command-ui 取消配置写入时保留草稿且未生成命令，确认后两种 shell 均可运行 webtest -v。独立用 PYTHONPATH=tests/ui python3 -B 从标准输入运行 verify-nginx-commands.py 的内存副本，在第二次开窗删除前追加编辑操作。打开 alias-edit 对应记录，核实名称 webtest，输入 ignored 后按 alias-cancel，等待编辑器消失，逐字节比较 alias.json 和 webtest 包装脚本均未变。再取消删除、确认删除和移除 PATH，退出 0。追加操作仅作独立复核，未修改测试文件。

PARITY module.nginx nginx.goal.alias post-nginx-independent APPROVED d34e11b996d16e0c83bcb15edc8abd87854dfd7b631c13c437445920e406e026

PARITY module.nginx nginx.goal.path post-nginx-independent APPROVED 45a22d5e86855e310b9ac5e01ed1a99cb9a5861cad21452450d8393ff7cd7679

PARITY module.nginx nginx.goal.scan post-nginx-independent APPROVED 6d9b40a5193e1af6bc40e346cf4accd7dd3075d12f1df7b32dd68315dbf97c05

## 最终验收复核


installations.first nginx.goal.selection.forward 对照身份变更与有效旧偏好，自动回退发生在手选前。

installations.coexist nginx.goal.scan.forward 受管、PATH 和自定义重叠仅探一次，失败行独立，按数值排序。

installations.path nginx.goal.path.forward 登录 shell 首命中与别名独立，外部改向保护沿用命令环境实测。

installations.rows nginx.goal.notes.forward rows11 同版双程序重开保留独立备注和选择，坏行不能启动。

cache.restart nginx.goal.scan.reverse 核对 fd793df 同根重开及实际探测计数，结合新身份实测，目录枚举另计。

## 32d035eb 发现与偏好增量

dfinalunit 覆盖默认候选和显式根优先级。d-legacy 实窗只使用 PhpWebStudy 的目标程序，未出现 FlyEnv 副本及卸载隔离副本，结束后文件仍在。检查扫描在运行版本命令前过滤隔离目录。备注、选择和命令偏好仍取私有 state 的父目录，未迁移或覆盖原 PoC 配置。同版本排序继续保留原私有包的权重。

## FrankenPHP 共享实现增量复核

7315700b 至 a826c4f0 的[独立影响审查](frankenphp-service-post.md)由 `/root/post` 完成。仅更新该表列明的既有行为摘要，保留原审查角色和证据。没有对这些目标重新迁移或扩大验收范围。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。
