# llama.cpp 旧数据副本 · macOS arm64

基准 FlyEnv c39c72d。macOS 15.0.1 上从同一原版源码构建的 Electron 39.8.10 隔离会话读写真实 IndexedDB。原版存储写入模型和设置，导出器在另一个临时会话读取复制出的库。五个用例验证有效 V2 优先、缺失和过期回退 V1、两类损坏报错、运行时选择、拒绝覆盖输出及源副本哈希不变。[原版与导出探针](../../../../../tests/parity/llama-legacy/run.py)

原生插件用隔离根完成预览取消、单次确认、路径重绑定、拒绝重复导入和拒绝覆盖现有设置。模拟未完成提交后重开，恢复原版本选择，只移除有所有权标记的部分发布及遗留暂存。额外验证过期选择、带空格和单引号的文件名、非回环密钥约束、Hub sidecar 及 runtime 的相对 dylib 别名。真实 `llama-server` 从新私有根启动已导入的小 GGUF，随后停机。测试模型 SHA-256 为 `270cba1bd5109f42d03350f60406024560464db173c0e387d91f0426d3bd256d`。[55 项定向验证](backend.log)

独立实测以原版 Electron 刚生成的 V2 副本进入生产 AppKit 设置。英文浅色 1200×800，经 NSOpenPanel 两次选择确切的 JSON 和文件夹，分别取消和确认。取消保留空目标，确认后恢复选中模型、运行时、端口 9086 和上下文 2468。重开同根仍可见，原资料与备份哈希一致。独立视觉对照确认两项原设置页签及表单顺序，新增右侧导入入口。单行长路径会截断，自动化读取了完整值。原版没有对应的导入弹窗。中文版、最小窗口及当前签名包内导入待复验。[实窗日志](window.log) · [预览](en-1200-light-import-preview.png) · [完成](en-1200-light-import-complete.png)

~~~sh
python3 -B tests/parity/llama-legacy/run.py
FLYENV_LLAMA_TEST_BIN=/path/to/llama-server \
FLYENV_LLAMA_TEST_MODEL=/path/to/stories260K.gguf \
cargo test --locked --offline -p flyenv-llama-cpp -- --include-ignored --test-threads=1
node --experimental-transform-types --test plugins/llama-cpp/render/settings/controller.test.mjs
python3 scripts/check-wire.py --write --self-test
python3 -B tests/ui/verify-llama-legacy-import.py \
  --runtime /path/to/llama-server --model /path/to/stories260K.gguf \
  --screenshots-dir "$(mktemp -d)"
~~~

独立用户授权的旧模型根适配到新私有根。密钥和外部聊天模板需重新选取。预览计数为候选，整批提交前会验证实际模型、运行时和目标冲突。[导入说明](../../../../../scripts/legacy-llama/README.md) · [独立后审](../../../reviews/llamacpp-legacy-post.md)

`python3 -B scripts/test-archive-macos.py` 用已有 ad hoc 签名应用和当前插件 worker 验证归档。解包后助手与应用的签名有效，辅助进程应答，三份迁移工具文件与源码逐字一致。这里使用旧版应用作为归档输入。严格 Clippy 仍有四条既有规则诊断，保留原代码。仅放行这四条的定向 Clippy 通过。
