# 原版 macOS NodeJS .npmrc

固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。在仓库根执行 `python3 -B tests/parity/original-renderer/node-npmrc-probe.py --original-checkout ../FlyEnv --screenshots-dir "$out"`，指定独立临时目录。使用已有 Electron 依赖、私有配置和内存文件边界，中文深色与英文浅色各九张。渲染 Nodejs/Index.vue、Config.vue、公共 Conf、Monaco 与原版样式，其他标签只作定位。原版普通文件 I/O、系统面板与 Finder 改为记录请求，未读真实用户文件。

[字段、DOM 及调用记录](node-npmrc-renderer.log)。源码编辑器英文从 (303,87) 起 866×615，中文从 (68,87) 起 801×615。英文常用三列，首卡 (319,103) 267.33×135。中文两列，首卡 (84,103) 376.5×135，间距均为 16。成功提示 y=16 高 42。

| 窗口 | 原文 | 八项 | 下拉 | 联动 | 草稿 | 保存 | 缺失 | 缺失常用 | 空文件常用 |
|---|---|---|---|---|---|---|---|---|---|
| 1200×800 English | [ini](original-en-node-npmrc.png) | [common](original-en-node-npmrc-common.png) | [select](original-en-node-npmrc-select.png) | [linked](original-en-node-npmrc-linked.png) | [draft](original-en-node-npmrc-draft.png) | [saved](original-en-node-npmrc-saved.png) | [missing](original-en-node-npmrc-missing.png) | [missing-common](original-en-node-npmrc-missing-common.png) | [empty-common](original-en-node-npmrc-empty-common.png) |
| 900×800 中文 | [ini](original-zh-node-npmrc.png) | [common](original-zh-node-npmrc-common.png) | [select](original-zh-node-npmrc-select.png) | [linked](original-zh-node-npmrc-linked.png) | [draft](original-zh-node-npmrc-draft.png) | [saved](original-zh-node-npmrc-saved.png) | [missing](original-zh-node-npmrc-missing.png) | [missing-common](original-zh-node-npmrc-missing-common.png) | [empty-common](original-zh-node-npmrc-empty-common.png) |

原版选 taobao 改写五个已启用项和一行注释。禁用字段后立即保存时尚未观察到变化，等待后导出可见。导入后立即保存没有写入。缺失文件原版先触发一次读取错误，再显示只读提示和空白常用区，四个文件按钮禁用。已有空文件仍有八卡，启用 disturl 后出现字面 npm，选 huawei 才变为 URL。原版编辑器卸载出现 Canceled 日志。上述行为分别在[清单](../../../../modules/node-npmrc.md)中记录继承与差异。
