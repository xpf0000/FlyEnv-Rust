# 语言项目抽屉与在运行项目编辑

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。以 LanguageProjects/ProjectEdit.vue 的组件树、Project.ts、ProjectItem.ts、ports.ts、style/index.scss 和[同态 Vue 运行结果](../evidence/macos/original/lang-projects/README.md)为准。复用已审 [PE](../reviews/project-edit-post.md)、[环境写入](../reviews/project-file-generation-post.md)、[运行环境](../reviews/project-runtime-env-post.md)和 LPL。升级聚焦视觉、交互和编辑期间的实际失败边界。

| 编号 | 源码去向和验收 |
|---|---|
| LPE1 | index.vue、Project.ts:169–213/271–293 共用 ProjectEdit，Node、Python、Go 的专属操作在列表插槽。Projects → ProjectEditor，沿用原版 550 右侧 Sheet、蒙层不关、固定 55 nav、pl-3 pr-5、左图标与标题整块关闭、Esc、p-3 内容、p-5 分组、底部留白。保存 busy 防重，加载图标可见。锁只拦新增。取消不写，选择器或输入法占用时 Esc 不关闭抽屉。 |
| LPE2 | 基本信息与版本常显，新增空值、端口 3000、服务开。下拉未选显示 Select Version，首项使用系统环境，列表只取有效 version、bin，选择更新三元组，系统清空。同路径换版仍可重选，失效原值不隐式重绑。运行时列表沿用已装扫描缓存，展开和失效重试。 |
| LPE3 | 服务关闭隐藏后续表单但保留草稿。Command/File、小分段、多行原文、sudo 默认关、无额外终端开关。ProjectDraft.startFile 选文件取父目录，手输不改目录，空命令才补 ./basename。目录、文件、隐藏路径、取消单测或实测，未验明列。macOS 普通环境路径按钮同原版 chooseRoot，默认选目录，读取按文件，可手工填写路径。RoadRunner 与 Swoole CLI 选文件。 |
| LPE4 | 主端口与附加输入单独草稿。ProjectEdit.vue:125–178、397–435、565–612，保留 JSON 字面、非数组重置、旧记录缺失和已有数组清空的区别、增删和警告。仅服务校验，无效不提交，item 变化清全部错误，端口变化只清端口组，非服务隐藏项不覆盖存储。新增空数组由原生协议明确序列化，原版在未设置时可省略。 |
| LPE5 | 环境 none/specify/file 分段，配置与日志两个 FileEntries，空态、标题 +、可增删多行、名称和路径 trim、选文件空名补 basename。PID 文件在尾部。维护项目绑定和选取授权，拒绝迟到覆盖。读写失败在当前抽屉可见。 |
| LPE6 | 全表单保存经 ProjectStore → Rust revision、项目 ID、路径、许可、环境确认和进程锁。新增先准备环境后插首行，原版 macOS 文件错误提示后可继续，不自动信任。编辑保留状态，运行中改启动设置先核验能否受管，已知不支持或坏路径不能先停掉健康实例。停失败不写不续启，已落盘的重启失败展示实际错误。macOS 完整编辑即使只改备注也按原版重启原运行项。行内快编只改备注则保留受管 PID 和日志。显式保存触发的交互授权不传给后台启动。 |

抽屉拥有草稿、选择及失效标志，卸载忽略迟到选择。模块持有写入，Rust 负责进程身份和回收，独立行失败不回滚兄弟。原版特殊 sudo 与外部 PID 启动另需结合 Helper 和登记身份审查，本包不声明支持，不引入 sudo 或裸 PID 杀进程。无关构建及平台排除。

历史 4374c404 提取公共表单，d73cda4b 读取时重新实例化 ProjectItem，42dce943 数据目录门禁，f84aed13 加 stop 严格 true 守卫，bae40f9f 附加端口。原版 scripts/language-project-ports-test.ts:240 起运行真实表单处理器。结合旧 043533fa 的 macos-custom-terminal-test 和 885e2c2b^ 的 renderer-operation-boundaries-test 既有调查，后两者在本包不冒充实跑。
