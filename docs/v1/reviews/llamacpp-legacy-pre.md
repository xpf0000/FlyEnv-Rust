# macOS llama.cpp 旧版数据副本前审

独立 reviewer llama_legacy_preflight 对照 FlyEnv c39c72d 的生产入口。证据仅来自固定源码、旧有测试及两次独立 Electron 进程的隔离夹具。

- 会话根通常为 Library/Application Support/FlyEnv，存在旧 PhpWebStudy 时原版沿用旧根。运行数据根通常为 ~/FlyEnv，已有 ~/PhpWebStudy 优先，FLYENV_DATA_ROOT 可覆写。运行数据在 server/llama-cpp 下，含 models、runtimes、secrets。V2 的 service.modelsDirectory 可以指定另一处模型文件夹。
- renderer 存储为会话根下 IndexedDB/file__0.indexeddb.leveldb。原版 file:// 页面用 localForage 的 localforage 数据库、keyvaluepairs 对象仓库。三个键为 flyenv-llama-cpp-models、flyenv-llama-cpp-settings、flyenv-llama-cpp-settings-v2，包装为带 data 与可选 expire 的对象。V2 优先。仅缺失及过期允许回退 V1，读取失败和坏 V2 必须保留并报错。已淘汰的 runtime-variants 和 hub-catalog 属缓存。
- 当前运行时选择来自 Electron 用户根的 user.json，键路径为 server.llama-cpp.current。原版用 path 和 version 匹配。只从授权副本读这两个字段，再匹配、验证新安装的 bin，沿用 Rust VersionPreferences 保存。
- 正常导入须区分模型文件副本及原绝对路径。Hub sidecar 的 localPath 绑定原位置，内容须根据目标真实根重建。无 sidecar 的本地模型键含原绝对路径散列，迁移时同步改写主模型配置键、服务所选键及受管投影、模板、draft 引用。外部引用和 API 密钥需分别授权。PID、日志、缓存与临时目录不作启动状态导入。
- 可复用现有原生用户文件选择器、配置写入、许可旧文件身份校验、受管模型目录和版本偏好仓库。现有 llama.cpp 空根会自动建立 V2。正式导入需要支持预览已有目标、取消、冲突、部分失败恢复及重复导入，保持源副本只读。
- 固定原版的 storage、profiles、catalogue、modelPaths、runtime-install 共 35 项通过。885e2c2b 删去的旧运行时专项脚本最后见于 043533fa。Electron 探针用生产同源存储写 V1 及模型，再用原版仓库生成 V2，关闭后只复制 IndexedDB，由另一进程从新会话成功读回三键及相同选择。[可复现探针](../../../tests/parity/llama-legacy/run.py)
