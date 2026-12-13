# SDKMAN 首次安装后审

复核 sdkman.manager-bootstrap。sdk_setup_review 核对固定 Vue、两个命令的依赖顺序、安装状态、结束重查、Homebrew 与 SDKMAN 写入互斥。首审指出普通交互 PTY 可能遗留子进程，以及 Bash 发现未考虑非默认 HOMEBREW_PREFIX。前者改用现有受管 PTY，后者补绝对自定义前缀。进程树回归与桥接拒绝通过。

[隔离窗口](../evidence/macos/sdkman-bootstrap.md)已覆盖确认、取消、两个命令错误、跨页与跨模块恢复、完成后检测及重开。原版在新终端中执行发行脚本，当前先提示 Homebrew 与个人 profile 可能被修改，并使用 HTTPS 约束。仍需真实的软件管理器安装验收，按部分通过记录。
