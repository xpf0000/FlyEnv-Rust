# 服务页 RSS 复查

在同一台 Mac 按新、旧、旧、新的顺序各启动一个 Release，每轮创建新的临时数据根。等待 4 秒后用仓库脚本 `python3 docs/evidence/terminal-memory.py <PID> 0` 采集五个半秒间隔的样本，然后结束本轮进程。脚本确认没有 PTY 子会话，通过 Darwin proc_pid_rusage 读取 physical footprint，并从 ps 读取 RSS。此处不进行窗口交互，避免页面切换改变采样范围。

四次服务页宿主 RSS 中位数为 82,960、83,840、296,752、295,888 KiB；physical footprint 中位数为 33,202、33,490、164,850、164,370 KiB。新旧都出现两档明显不同的值，每一档的两版差异均小于 1 MiB。单轮 RSS 无法估计版本带来的独立增量。触发高占用档位的条件仍未定位。[采样表](summary.tsv)
