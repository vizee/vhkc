# VHKC 异机测试任务单

把解压后的整个目录交给测试 Agent。先读完本文，再复制 TEST_REPORT.md 作为本机报告。目标是在 Windows 10 和 Windows 11 x64 **各一台独立测试机**上确认真实桌面输入。单台 Agent 只报告自己实际执行的环境。

**最关键的证据是空白记事本通过 VHKC 得到一行小写文本 `hello vhkc`。** 驱动 Ready、报告提交成功和文本出现分别计分。此前 Server 2025 的 RDP 会话只验证了驱动和通信，未观察到文字。不要预设原因。

## 入口与边界

- 默认从 vhkc-agent-test.zip 解压到可写的空目录。测试机不需要 Rust、WDK 或外部驱动目录。只用源码的 Agent 可在构建机仓库根目录以 PowerShell 7 执行 `./tests/package-agent.ps1`，再传输 dist/vhkc-agent-test.zip。不要重新签名或替换内嵌包。
- 仅在已授权、可恢复快照的隔离环境运行。测试签名驱动需要实验室管理员预先配置合适的测试启动环境及证书信任。脚本不负责配置。不得自动修改引导、Secure Boot、完整性策略、证书信任或强制重启。缺少条件时记录 BLOCKED，附输出并联系环境负责人。
- 进入 VM 本地控制台，使用 VMware 控制台、Hyper-V 基本会话或物理桌面。保持登录、解锁且没有其他用户操作。避免 RDP、增强会话、服务会话及锁屏。仅有 RDP 时可做环境和安装检查，跳过发送按键的步骤并标明 BLOCKED。不要为切换会话强制断开用户。
- 测试会真实影响前台。关闭敏感窗口和全局热键工具，使用专用空白记事本。禁止 SendInput、粘贴、UIA 写值、脚本写文件或手动补输入。允许用截图和只读 UIA 验证文本。不要发送 Enter 或额外快捷键。
- 保留每条命令的输出和紧接着的 $LASTEXITCODE。以下代码块是顺序步骤，逐条检查再继续。非零退出、非预期状态或重启要求均停止后续依赖步骤。先取证再按 M 清理。若出现 RebootRequired，记录并交由授权人员重启，之后重新检查状态。不要把退出码 0 单独判为通过。

## A · 环境与完整性

在传输前后分别运行 Get-FileHash 核对 ZIP 的 SHA-256，与发送端独立提供的值比对。校验通过才解压。在解压目录打开提升权限的 PowerShell，先审阅脚本。

~~~powershell
./preflight.ps1
qwinsta
~~~

预期 Kit hashes OK、Windows 10/11、CPU Architecture 9、Elevated True、Console 会话、测试证书未过期且 Root 和 TrustedPublisher 均存在。确认 testsigning 启用，输出缺失需核实。当前包证书指纹为 `3DD038FE95FC90508E6AF20B26F94B9347A4AE96`。目录内哈希清单只能检出文件变化，不能单独证明来源。脚本被策略阻止时请管理员审阅，不绕过策略。

记录初始状态。**只有初始状态为 Absent 才进行全流程**。出现 Staged、Created、Ready 或 Busy 时不要卸载他人已有设备。另取干净快照。预检脚本会执行状态查询，不执行安装和输入。

## B、C · 从零安装

~~~powershell
./vhkc-test.exe absent
./vhkc-test.exe uninstall
./vhkc-test.exe install
./vhkc-test.exe install
./vhkc-test.exe
sc.exe query vhkc
pnputil.exe /enum-devices /instanceid 'ROOT\VHKC_DE592A8B\0000' /relations
Get-PnpDevice -Class Keyboard -PresentOnly | Where-Object InstanceId -like 'HID\HID_DEVICE_SYSTEM_VHF*'
~~~

依次预期 absent OK（含 new 返回 NotInstalled）、Complete、Complete、Complete、Ready 且 busy=false、protocol=1。服务 RUNNING，根实例 Started，VHF 键盘状态 OK，重复安装没有新建第二个根实例。旧版 PnPUtil 不支持 /relations 时用 Get-PnpDevice -InstanceId 'ROOT\VHKC_DE592A8B\0000' 补查。

## D、E、F · 报告、桌面键态与异常退出

本地控制台打开空白记事本。可用无焦点切换的 Agent 命令执行器运行以下命令，确保前台是安全的测试窗口。保持物理键盘松开，每次结束都复查状态。

~~~powershell
./vhkc-test.exe transport
./vhkc-test.exe keys
./vhkc-test.exe recover
./vhkc-test.exe
~~~

- D 预期 transport OK。检查单控制器、活动卸载拒绝、重复按下松开、第七键溢出和释放后复用。子进程按住 F19 跳过 Rust 析构退出，父进程重新认领并按下另外六键。此项不观测桌面。
- E 预期 keys OK。GetAsyncKeyState 实测左 Shift、F13、F18 按下和释放。记录失败的 VK 值。F14–F17 参与组合，但没有逐个读取桌面状态。
- F 预期 cleanup OK。子进程确认 Shift 已按下后跳过析构退出，父进程检查桌面 Shift 已释放并重新连接。子进程退出码 86 属于预期，父进程必须返回 0。不要单独运行 crash 或 exit-held。
- 最后应 Ready 且 busy=false。若按键疑似卡住，停止输入并先清理。D 成功不能替代 E 或 F。

## G · 记事本端到端验证（必测）

1. 关闭其他记事本窗口，创建一个全新、未保存的空白文档，切换为英文 US 布局，关闭 Caps Lock 和输入法组合状态。记录空白编辑区截图。
2. 执行下面的命令。启动后有 10 秒时间点击空白编辑区并保持焦点。Agent 若同步执行会阻塞操作，应先把编辑区置前，再用不激活终端的后台命令执行器运行。不要在终端、搜索框或地址栏里接收测试文字。

~~~powershell
./notepad-check.exe type
~~~

3. 程序在每次按下前检查本地会话、前台记事本和编辑控件、修饰键状态。它用驱动逐个发送 10 个字符，不发送换行。约 12 秒后截图，读取编辑区原文。逐字比较 `hello vhkc`，只有一个半角空格，无额外字符。不要用控制台程序打印的提示作为证据。
4. 只有返回 0 且编辑区精确一致才算 PASS。程序返回 BLOCKED 或 STOP 时记录焦点、会话和记事本版本，部分新版编辑器类名可能不受支持。若返回成功但文字缺失、重复、错序或为空，记录 FAIL 和实际文本。重新创建空白文档最多复测一次，保留两次结果。文档不要保存。

## H、I · 设备重启与睡眠

~~~powershell
pnputil.exe /restart-device 'ROOT\VHKC_DE592A8B\0000'
./vhkc-test.exe
~~~

H 仅对本次创建的根实例操作。等待重新枚举，最多 10 秒，确认 Ready，再复测 D 和 G。I 查看 powercfg /a，仅在设备支持且已授权、有人可唤醒时安排一次真实睡眠。记录睡前状态、睡眠和恢复时间，唤醒并解锁后复测状态、E、F、G。不支持时写 SKIP。现有程序只测恢复后重新连接，不覆盖跨睡眠持有原句柄，另列未测。PnP 重启不能替代睡眠。

## J、K · 重装与单文件发行

~~~powershell
./vhkc-test.exe uninstall
./vhkc-test.exe absent
./vhkc-test.exe install
./vhkc-test.exe
./vhkc-test.exe uninstall
./vhkc-test.exe absent
~~~

验证两次卸载均 Complete，重装后 Ready，两次卸载后均 absent OK。K 在无 WDK、无源码的干净测试机完成预配置后，从 Absent 开始。只复制 vhkc-test.exe 到新建空目录，在该目录执行 install、无参数查询、transport、uninstall、absent。检查没有旁置 SYS、INF、CAT。只在开发机换目录测试属于部分验证。

## L · 负向与开发者补测

分开使用干净快照并记录各子项。预期失败也要保留错误和前后状态。

- 未提升权限且 Absent 时执行 install，预期 PermissionDenied。签名负向使用从未信任此证书的干净环境，管理员执行 install，预期签名失败，记录实际错误码。不要删除既有证书模拟失败。
- 有源码的专用机器可用 pnputil /add-driver .\assets\x86_64\vhkc.inf 仅导入包，查询应为 Staged，再运行 install 验证 Ready，最后卸载。
- 源码仓库中已安装且空闲时执行 cargo test --locked --lib kernel_validation -- --ignored，验证错误 ABI、非法长度、无效键值和第二句柄。此项不等于安装了另一版驱动。只有具备受信任的不兼容实验包时才单独检查 new 返回 Incompatible。不要为测试更改正式驱动。
- 源码仓库从 Absent 开始可单独执行 cargo test --locked --test api lifecycle -- --ignored，串行跑两轮。不要与其他安装或控制任务并发。

## M · 失败处理与清理

先记录错误原文和状态，保留本次时间范围内的相关行。

~~~powershell
./vhkc-test.exe
sc.exe query vhkc
Select-String -Path "$env:windir\INF\setupapi.dev.log" -Pattern 'vhkc|VHKC_DE592A8B' -Context 1,3 | Select-Object -Last 8
~~~

签名错误 0x800B0109 时核对测试证书信任。Created 时记录问题码和根实例状态。出现 Code 39 时附 SYS 哈希和实际构建来源。Busy 时结束本次控制器并等待清理。若 Ready 但输入失败，分别附 D、E、F、G 结果，不直接归因 RDP。

关闭本次测试进程。只有确认初始 Absent 且本轮创建了设备或包时才执行 uninstall 和 absent。不得强删 OEM INF、其他键盘或他人设备。复核原有键盘仍在，回滚专用快照或让环境负责人恢复本次新增的信任和启动设置。提交填好的报告及脱敏证据，注明尚未验证的项目。
