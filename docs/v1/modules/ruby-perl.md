# Ruby 与 Perl 的 macOS 对照

主审先核固定版 c39c72d 的 Ruby、Perl 下 Module.ts、Index.vue、aside.vue、fork/module 的扫描及目录方法、Version.ts 和 VersionManager/index.vue。已运行隔离原版 renderer。1200 × 800 英文浅色的项目、菜单、Service 和版本源先行复拍。以两条记录、同样搜索和横向滚动重放，避免把不同版本、路径、环境标记和焦点当成布局差异。

- R1 各自按模块持有项目。有项目、Service、Version 三页，Ruby 项目菜单在 Sublime 后提供 RubyMine，Perl 没有。项目表 940 宽，在 882 可视宽度保留滚动 58，项目菜单 14 和 13 项。运行者为项目，保留组控、项目授权、启动组和托盘能力。原版解释器无配置、专属日志或服务进程。
- R2 按原版自定义目录、PATH、标准目录、旧版 app 与多 Cellar 复用现有扫描和缓存。Ruby -v，Perl --version，输出截取 2–5 个数字段，忽略补丁标识，保留失败行。按可执行文件真实路径去重，失效时重验。MacPorts Perl 5 的带版本名和 Ruby 自定义 /opt/local/lib 分开验证。为防止同目录不同版本运行错解释器，沿用原生受管进程的私有命令别名。验两个不同版本 HTTP、重开、日志、回收、外部替换和缓存命中。
- R3 两者均只有 Homebrew 与 MacPorts，标题链接仍指向原版各自的发布页。Ruby Homebrew 查 ruby 及 ruby@数字版本，Perl 精确查询 perl。MacPorts 按原版名称、类别和描述验证，Ruby 原例用 erl 判断安装的错误改为查询该端口自身的安装状态。只集成包管理器相应动作。不实现软件构建。
- R4 设置入口、PATH 与 Alias、Playground、MCP、安装授权、桌面终端、用户数据迁移按所属业务列项核对。没有新增原版未提供的生态管理器。

长任务沿用版本缓存与扫描批次、已有的 CatalogOperations 和终端会话管理，退出销毁会话，完成后刷新相关来源和已安装列表。项目 ID 对应独立监管实例，停止和重开重验目标，不修改包或用户数据来制造安装状态。未在实际系统上更改 Homebrew、MacPorts、PATH 或配置。

[独立业务审查](../reviews/ruby-perl-pre.md)和[原版复拍](../reviews/ruby-perl-visual-pre.md)均在实现前完成。保留[原版关键状态和测量](../evidence/macos/original/ruby-perl/)。原生起点 233b15a 没有 Ruby、Perl 注册和安装提供者，只有模块图标与通用编辑器枚举。R1、R4 复用已有语言项目和各自消费者。R2、R3 在已有缓存和目录查询之上适配解释器差异，禁止借用静态安装入口。
