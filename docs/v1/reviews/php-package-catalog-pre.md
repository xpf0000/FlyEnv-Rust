# PHP 系统版本库前审

独立 reviewer php_brew_catalog_pre 先从 c39c72d 盲审，再与[主清单](../modules/php-package-catalog.md)核对。实拍和可执行断言见[两套语言主题对照](../evidence/macos/original/php-catalog/measurements.md)。

- PHB1、PHB2 采纳双入口独立页签、共享来源和 tap 非阻塞回调，区分新增与已存在。
- PHB3、PHB4 补齐 Core 限定、批量失败、活动 Cellar、opt 链接归属、无证据回退及冲突行复制。
- PHB5、PHB6 补齐存在性探测、五包、旧版逐包传参以及原版脚本与复制命令差异。系统软件操作交给管理器。

php_brew_catalog_pre 核对 14 图及清单，批准 PHB1–6 开工。目录缓存命中重挂也查升级快照。linked_keg 缺损不再查旧版本。裸名或 homebrew/core 显示 Homebrew Core。未模拟 tap 已存在和失败回调，另测。
