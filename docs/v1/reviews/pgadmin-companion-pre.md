# PostgreSQL 打开 pgAdmin 4 的独立前审

业务原版固定在 `c39c72d`。调查先从 PostgreSQL 页面追到 Python 选择、IPC、私有安装、桌面引导和停止，再用真实 pgAdmin 及两版数据库复验。本文是迁移前提和验收条件。

## 用户入口与依赖

- PostgreSQL 页仅在有运行版本时显示入口。点击从已安装表找第一条运行行，以其完整 bin 查自定义数据目录，否则用原版按 major 的默认目录。进入时同步刷新 Python 清单和应用的 PATH 缓存；3.9–3.13 中第一个处于应用环境的候选优先，否则选最高 major/minor/patch。3.14 即使已在环境中也不合格。对所选 python 和私有 venv 分别执行版本检查。无运行版本失败，无兼容解释器提示 Python 模块，重复点击只开一个任务。
- 渲染层深拷贝两份 DTO 后调用 `app-fork:postgresql/openPGAdmin(version, dataDir, python)`。首装通知遇专属 code 200 持续显示，最终 code 0 才将回环 URL 交系统浏览器；结束时关闭通知并释放订阅，失败显示模块错误。原版吞掉系统浏览器打开失败。新实现应从当前可信运行收据确定数据库，覆盖组启动 B、界面选择 A；Python 刷新与现有查询所有者共享。普通桥接请求无需接收任意命令、数据库目录或 URL。
- 搜索入口为 `src/render/components/PostgreSql/{Index.vue,PgAdminPanel.ts,PgAdminPython.ts}`、`src/fork/module/Postgresql/{index,pgAdmin}.ts`、`src/shared/WebPanelInstallNotice.ts`。历史 `8aaeb475` 修复不能序列化的 Vue 对象，`697bd2c4` 以真实版本复核支持范围。

## 首次初始化与重开

- 单个 PostgreSQL 模块共享一条并发打开任务以及私有 `pgadmin4/{venv,data,log}`。在 Unix 将 root/data/log 设为 0700。新建 `--without-pip` venv，先探测已安装包的元信息和脚本，再决定修复。pip 缺失先用 ensurepip；发行版缺 ensurepip 时原版下载 3.9 专用或通用 get-pip，随后再次运行 pip 版本确认，再私有安装 `pgadmin4`。原版无包版本锁。Linux 的分拆包、无网络／中断、二次打开无重复安装需要各自覆盖；本次使用本机已有发行包，未执行下载。
- 生成的桌面配置指定 127.0.0.1、独立 SQLite、会话／存储／日志目录和 `SERVER_MODE=False`。首启 setup-db → 桌面用户 bootstrap → load-servers → 精确登记核验 → 写出两个身份 ID 与完成标志。三份文件同时存在且 ID 是正的 SQLite 64 位整数字符串才认为已初始化。修订 `21bb13c6`、`9542132a`、`187b2106` 涉及初始化次序及免网页登录。首次为桌面账户生成内部随机材料；返回 URL 仅为回环地址。
- 预登记一条 Servers / FlyEnv PostgreSQL、主机 127.0.0.1、数据库 postgres、数据库角色 root、SSL prefer。后续按 userId/serverId 精确核对原条目再更新端口，已保存的连接口令保留。其他注册项和最近连接可以独立存在。`cb9c9a89` 专门修复对已保存凭据的破坏。桌面会话与 PostgreSQL 角色认证各有验证；现 Rust 配置允许私有 socket trust，TCP SCRAM 仍要求用户提供数据库凭据。
- 原版从 postgresql.conf 首个匹配的显式有效数字 port 取值，缺省 5432；未解析 include 或 PostgreSQL 最终优先级。登记端口支持 1…65534。面板默认从 5050…5070 探测，端口冲突至多两轮，从另一端口再起。有 PID、监听者属于该树且 HTTP 可达才复用；原版的 HTTP 检查接受任意状态码。本次原型验收实际同源桌面页响应 200，后续产品需覆盖服务启动后磁盘配置已改但尚未生效的端口。

## 进程与独立终态

Unix 启动私有 venv 的 Python 和发行包内的 pgAdmin4.py；Windows 采用 Scripts/python.exe、存在时优先用 pythonw.exe。原版能识别真实解释器路径与精确私有脚本组合，Windows 处理斜线、大小写和带空格的路径。包元信息损坏时仍可按私有脚本路径识别；只读 PID 文件不足以证明进程归属，认不出在用者时明确失败。启动后重新读取 PID 收据，持久化与健康均成功后才保留端口。收集已验证的进程树后按系统策略停止，退出确认沿用整树快照；单停 pgAdmin 不停数据库，停数据库则先停其面板。两个 PID 文件分离。历史 `57bf8c24`、`5d9b17f7`、`1eaefd62`、`fbfea3d2`、`ba5cc24e`、`b7cd3eca` 涉及 PID 隔离、路径判定、级联和快照复用。

## 独立实测

使用 macOS arm64、Python 3.13.3、真实 pgAdmin 9.17。本仓库的回放脚本从原版 Git 对象取生成函数和选择器，核对 Python 兼容及环境优先、登记端口上界、Windows pythonw 选择、PID 持久化失败清理及监听树。固定的 TypeScript 夹具与实际 SQLite／HTTP 步骤均执行。[回放脚本](../../../tests/parity/verify-original-pgadmin.py) · [固定契约断言](../../../tests/parity/original-pgadmin-contract.ts.fixture)

- 使用 pgAdmin 发行包的 RECORD 逐文件校验后 APFS 克隆到全新 venv，排除本机配置和数据库。另设私有 HOME 和每次新建的 SQLite、日志、PostgreSQL 数据目录、回环端口。macOS 沙箱限制面板访问原数据目录和非回环网络。实际运行原版产生的 bootstrap、核验、identity 和 reconcile，登记端口变化后，合成凭据字节与保存位均逐一相等。
- PostgreSQL 17.10 与 18.4 两次各自完成 desktop HTTP 200、SQL 42、TCP 无密码被拒和面板单独退出后 SQL 仍成功。临时面板端口随机分配以便并行与隔离；原版的默认探测范围在源码中核对。该回放覆盖发行包、桌面注册及本机访问；原 Electron 整窗、产品路由、DB 级联及 Linux/Windows 真机需另验。最终 17.10 的浏览器页为 /browser/，端口 52349、面板 PID 85449、数据库 PID 85436；18.4 同页端口 52504、面板 PID 85752、数据库 PID 85737。没有打开系统浏览器或修改系统安装、数据库、已有面板。
- 较早快照 `043533fa` 的 `scripts/postgresql-pgadmin-pip-test.ts` 通过。同期 `postgresql-pgadmin4-test.ts` 在大量动态断言后因对内联函数文本的旧正则失败；固定 pin 的 `renderer-operation-boundaries-test.ts` 在后续无关旧插件源码断言失败。这两套全量脚本未记作通过，相关独立契约在上述固定源码回放中重验。

复跑时给 `--original` 提供有原版 node_modules 的 checkout，`--site-packages` 指向同一 Python ABI 的已安装 pgAdmin 发行包与依赖。分别使用两套 PostgreSQL 的 bin 目录。

```sh
python3 tests/parity/verify-original-pgadmin.py --original "$ORIGINAL_FLYENV" \
  --python "$PYTHON_313" --site-packages "$PGADMIN_SITE_PACKAGES" --postgres-bin "$POSTGRES_BIN"
```

后端首段可准入条件为真实已运行的 PostgreSQL、可信解释器与私有 pgAdmin 准备完成后，产生由本次监听和运行所有者共同证明的桌面 URL；新进程／已有进程／外部监听、单停／级联、安装失败与并发重试分别验收。真实下载和可用发行包版本、Windows/Linux 窗口及产品首次获取依赖的完整反馈单列记录。

## 与主清单对照及中断恢复

对照产品清单 `3a7507f`。第一段固定 9.17、以运行代次而非磁盘配置登记端口、要求真正访问本进程 /browser/、保留已可用安装和数据库。原版 3.9 专属 get-pip、无 ensurepip 的发行版及其他操作系统留给后续独立实测。增加一次原版 --replay-incomplete 复验：私有 PostgreSQL 17.10、pgAdmin 9.17 桌面已运行后保留 SQLite，再执行原版缺失初始化标记时的 firstStart 分支。从单条登记变成两条，原 ID 合成凭据变为 NULL，保存位归零。正常完整标记的 reconcile 仍保留凭据。首段应让半完成状态可继续或给出明确修复诊断；只要已有 SQLite，就不能单凭标记缺失重播 load-servers。
