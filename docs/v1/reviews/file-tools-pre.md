# 文件工具和面板按钮前审

2026-12-31，原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，Rust 5ec12a2dc5c313ba37e784bd0a81e39db5c18389 加[桌面插件接续](plugin-desktop-post.md)工作树。source_review 在未接收主清单时独立核对原版组件、正式调用和历史，原审摘要 6458bb5ea5033b50edb5e511df5aca10e709c026320bb948ecfff3e16274b2b0。交换后双方同意按用户图 1–5 和本仓 Nginx、RustFS 的既有规范调整下列入口。图 6 和 7 见[启动前审](search-compat-pre.md)。

* F1。Conf/index.tsx 已有查找、替换、草稿和常用模式，历史 47e2f7cb、f7a9f7e3。移除 sourceOnly、运行时项目及搜索引擎的隐藏条件。站点 Vhost 独立工具栏也要有右组，保持专属左组。系统 hosts 文件只搜索可见内容，复用原快照读取与放弃确认，缺 Helper 时仍可重试，不重复刷新。禁用、保存、导入导出、缺失、读取中编辑、关闭与切换文件均保留。
* F2。Log/index.tsx 包含文件、抽屉、项目和应用日志。跟随、轮询、截断、重新读取、清空和缺失语义保留。所有可见文件页右侧仅一个 52×32 查找和 52×32 刷新，接缝 1，左边保留打开与清空。只读日志不允许替换。测试既要覆盖原先缺失的按钮，也要保证已有入口不重复、搜索结果随内容更新。排除终端流和非文件文本框。
* F3。按 14dad9ba 和 verify-rustfs-delta.py，面板地球固定 32×32，内部 20×20 居中，图 5 原偏右 5。保留运行与依赖条件、提示、打开目标、失败色、忙态与减少动画。包含 Meilisearch、ZincSearch、OpenSearch、Temporal CLI、Numa、CLI Proxy API、ClickHouse、Neo4j、Temporal、OpenClaw 链接、RabbitMQ、NTP 用法和 frps。保留已达标入口与 phpMyAdmin 品牌图。无面板的服务不新增入口。不改变通用图标默认尺寸。

后审需比对真实原生尺寸、截图、主题、运行与忙态，并复核 Node 项目抽屉和应用日志原有的反向断言。实施前先用 Elasticsearch 三文件入口复现缺失。

F1、F2 悬浮按钮补审。source_review 核对原版 App.vue、FloatBtn/index.vue、style/index.scss、SGB11/12 和本仓 App.tsx、Main.tsx。任一悬浮按钮开启时底部的 40×40 圆钮距右、底各 20，会遮住主文件页刷新键约 16.5 点。按同层避让原则，主文件卡片的整个右组仅在悬浮钮显示时向左让出 20 点。保留全关和编辑时的位置，不改变项目、站点、系统 Hosts、应用日志等上层抽屉。双开、各自单开、全关、编辑、窄屏和刷新右缘命中均纳入核查。
