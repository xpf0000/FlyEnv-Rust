# A8.0 原版调查和可复现基线

工作从 main 的 b1120addd7738d4a38a7bac81f7640d8bc43efa9 开始，实施分支为 gate/a8-version-parity。相邻只读 FlyEnv 在 master 的 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。两端已跟踪文件无改动。目标工作区原有三份未跟踪任务书，无旧 A8 提交；本轮以 Version-Parity 任务书为准。A7 的 Stopping 观察及其他服务对齐留给后续服务任务。

A7 复测在 Darwin 24 arm64 上运行。Node 调度 fixture 在 64 模块中首次构建、扫描和状态读取各一次，隐藏运行服务每拍查询一次，退出后停止轮询。Rust 测试复核了两个许可、等待者超时、代次失效、同文件并发去重、文件更换及失败重试。实际运行命令、工具版本和退出码见 [commands.tsv](evidence/A8.0/commands.tsv)。ohmyrust doctor 识别了缺失的可选加速工具，未报告 blocking 项。

[同机扫描基线](BASELINE.md) · [原版链路和历史测试](LEGACY-ALIGNMENT.md) · [逐行为对照](VERSION-DISCOVERY-PARITY.md)
