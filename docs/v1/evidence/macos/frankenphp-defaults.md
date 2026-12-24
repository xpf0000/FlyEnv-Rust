# FrankenPHP 默认配置 · macOS arm64

起点 1c31dc349dd239ea582d7cd88e744f4a7eb2c263，产品修订 9c0602a59598be6a9a5379800a9f73bce4151304。原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。

## 来源与行为

独立前审 /root/pre 从 FrankenPHP/Config.vue、Index.vue、Conf/setup.ts 和 fork/module/FrankenPHP/index.ts 核对。主文件不存在时由配置页或启动初始化，按当时语言生成主文件及副本。主文件存在时即使为空也不修补副本。配置页重进时重读主文件，默认按钮点击时读取最新副本。

旧 Rust 的 configDefault 也调用初始化，导致主文件被外部删除后读默认可能覆盖原副本。改为仅限 FrankenPHP 的只读默认查询。配置页先读主文件，再检查副本。沿用公共接口，检查可用性时读取副本文本，原版此时只查存在性。缺副本时禁用，点击时重新加载。清洁重进时更新主文件，保留未保存编辑和修订保护。原版加载默认时也更新比较基线，直接保存可能无动作。Rust 仍以磁盘文本为基线，可显式保存。运行中保存前的配置校验保护未变。

## 验证

- `cargo test --locked -p flyenv-application --test franken_catalog default` 首次红测复现 configDefault 在空目录返回模板。修复后两例通过，覆盖带空格中文路径、缺主文件的孤立副本、空主文件、旧修订、软链、语言选择及默认线程注释。
- `python3 -Bu tests/ui/verify-caddy-actions.py defaults OUTPUT --frankenphp "$HOME/Library/PhpWebStudy/app/frankenphp/1.10.1/frankenphp"` 通过。正式窗口[首次生成](franken-native/defaults/first-open.png)两份文本一致，外部改主文件后重进可见。[恢复默认](franken-native/defaults/draft.png)读到打开后更改的副本，切页返回草稿还在。保存只写主文件，副本 mtime 未动。[缺副本](franken-native/defaults/missing-copy.png)禁用按钮。[外删主文件后点击](franken-native/defaults/passive-default.png)只读取副本，两份文件均未写入。
- 因配置重新挂载和读取次序变化，复测 `python3 -Bu tests/ui/verify-franken-native.py --mode restart --screenshots-dir OUTPUT --frankenphp "$HOME"/Library/PhpWebStudy/app/frankenphp/{1.10.1,1.12.2}/frankenphp`。1.12.2 隔离站点 [加载草稿](franken-native/defaults/restore-draft.png) 前后响应及主文件不变。修改根目录后保存才[换代](franken-native/defaults/restart.png)并响应新内容，副本不变。
- `cargo test --locked -p flyenv-application --test caddy_defaults only_missing_main` 通过。nsh check、架构检查、flyenv-caddy lib 与 flyenv-application franken_catalog 定向 Clippy 均通过。ohmyrust audit --cwd crates/modules/caddy 为 0 错误，已有布尔参数和 clone 密度两条提示。无桥接变更。

PARITY module.frankenphp frankenphp.config frankenphp.config.forward 9c0602a59598be6a9a5379800a9f73bce4151304 恢复默认仅载入草稿，端口 50403 保留 PID 44417，显式保存新根后切至 44543

## 本机一次性处理

用户要求一并处理此前确定的旧默认配置。本机 Native 的主文件和副本均逐字节匹配 7315700b 初始化模板。先备份，再只注释主文件 num_threads 2，保留回环 8181 和现有目录。默认副本使用当前英文原版模板并替换 Native 的日志和导入路径。两份配置在隔离根用同一 1.12.2 二进制 adapt --validate 校验，原位写入后核对内容。没有启停用户服务。手动加载并保存该默认副本将改为原版站点导入规则，不含旧示例监听。这次操作没有加入程序的自动升级流程。
