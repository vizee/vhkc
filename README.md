# vhkc

Windows 10 / 11 x86_64 的 KMDF + VHF 虚拟键盘开发版。Rust 0.1.0，驱动 1.0.0.0，协议 1。当前 SYS 和 CAT 使用同一临时自签名证书，仅供隔离实验室。普通 Windows 会拒绝安装。没有完成目标系统上的驱动加载和输入验收。测试版设置了 publish=false。

## 调用

使用本地 path 依赖或固定提交的 Git 依赖。Rust 构建只需常规 Windows Rust 工具链和 windows-sys，无 build.rs、WDK 或运行时下载。

~~~toml
[dependencies]
vhkc = { path = "../vhkc" }
~~~

~~~rust
use vhkc::{KeyboardController as K, Key, Error, Outcome};

fn provision() -> Result<Outcome, Error> { K::install_driver() }
fn input() -> Result<(), Error> {
    let mut kb = K::new()?;
    kb.key_down(Key::LeftShift)?;
    kb.key_down(Key::A)?;
    kb.key_up(Key::A)?;
    kb.release_all()
}
~~~

安装和卸载由应用显式执行。Outcome::RebootRequired 表示需要重新启动，重启后再次查询或继续卸载。控制接口的 ACL 仅授予 SYSTEM 和提升后的管理员，所以普通用户也可能在查询已启动设备时收到 PermissionDenied。示例会向当前交互桌面发送真实输入，只在专用测试环境运行。

* driver_status() 返回 Absent、Staged、Created { problem } 或 Ready。Ready 要求根设备启动、子树有已启动的 kbdhid、接口握手成功。problem 为配置管理器问题码，0 也可能表示子设备仍在枚举。协议号不一致时 new 和 install_driver 返回 Incompatible。
* 安装时在系统目录中新建受保护的临时子目录，释放内嵌资源，SetupCopyOEMInfW 导入驱动包，SetupDiRegisterDeviceInfo 注册固定实例，DiInstallDevice 在该实例上匹配驱动。等待就绪最多约 10 秒。失败可保留已导入包或已注册设备，查询后可重试或显式卸载。退出时尽力清理临时文件。进程被强杀时可能残留临时目录。
* 卸载只处理 ROOT\VHKC_DE592A8B\0000，检查硬件 ID、设备类、已绑定的 OEM INF 和内嵌 INF 的逐字节匹配。不会强制删除在用的包。发现其他版本或多个相同 INF 时保守报错。升级需关闭控制器，用原版库卸载、按需重启后用新版显式安装。保留各版本的原始安装程序。
* 全局事件协调库实例和管理操作。内核按文件对象认领控制权，拒绝第二个所有者。Drop 尝试清空再关闭，文件清理回调处理进程异常退出。D0 退出发送空报告，恢复后不重放按键。设备被移除后应用应重新查询并创建控制器。
* Key 是 HID usage，不代表字符。支持 6 个非修饰键和 8 个修饰键，超限返回 Rollover。重复操作幂等。驱动用状态副本构造报告，VHF 接受后提交。当前无 LED 输出、宏或 NKRO。

## 协议

独立设备接口 de592a8b-a362-4aa1-8bd4-9370ac27b318。两条 IOCTL 均为 METHOD_BUFFERED，要求读写权限。0x22e000 无输入，输出四字节 [协议, 占用, 驱动主版本, 次版本]。0x22e004 输入四字节 [协议, 操作, usage, 0]，无输出。操作 0 清空、1 按下、2 松开、3 认领。清空和认领要求 usage 为 0。VHF 报告使用 ID 1，随后是修饰位图、保留字节、六个键位。扩展 NKRO 时需同时更新描述符和状态编码，保留版本协商。

## 独立构建与签名

从源码仓库根目录运行 PowerShell 7，确保 x64 Rust 的 rustc 在 PATH。driver/tools.ps1 按 SHA-256 核验固定版 WDK、SDK NuGet 包、Microsoft VC 工具包和 Zig 中的 Clang。驱动构建脚本直接调用 Clang 的 MSVC 目标、Microsoft LINK 14.44、WDK KMDF 1.15 库、vhfkm 和 Inf2Cat。此开发构建流程独立于 Cargo，尚未做生产级 HLK 验证。

~~~powershell
./driver/tools.ps1
./tests/state.ps1
./driver/build.ps1
./.tools/microsoft.windows.wdk.x64/c/tools/10.0.28000.0/x64/infverif.exe driver/vhkc.inf
./driver/test-sign.ps1
cargo test --all-targets
cargo build --release --examples
cargo package --allow-dirty
~~~

test-sign.ps1 仅用于开发。它生成一次性密钥、签 SYS、重建 CAT、签 CAT，复制三件套及公钥证书到 assets/x86_64，清理临时 PFX。每次重签都会更换测试证书，需重新编译 EXE。安装器不导入任何信任、不更改启动配置。使用已获授权且预先具备测试签名条件的隔离 VM，按实验室流程核验证书并配置测试环境。缺少信任会得到 Signature，0x800B0109 表示不受信任的根。可查看 Windows INF 目录的 setupapi.dev.log。

正式发行前确认厂商与产品标识的归属，替换开发用 VID/PID 和提供者，更新 DriverVer，按 Microsoft Hardware Dev Center 当前要求提交并取得受信任签名。将返回的完整包替换 assets/x86_64 中三件套，移除 test.cer，若增加文件同步更新 PACKAGE。用 SignTool verify /kp /v /c vhkc.cat vhkc.sys 及同目录 INF 做目录成员和内核策略验证。确认许可证和发布元数据，完成双系统验收后解除 publish=false，检查 cargo package --list，再发布。禁止提交私钥或以测试包作为正式版发布。

## 验收

异机测试请先读 [Agent 测试任务单](docs/AGENT_TEST.md)，填写 [报告模板](docs/TEST_REPORT.md)。构建机运行 `./tests/package-agent.ps1` 即可生成独立测试包。

在干净、可恢复快照的 Windows 10 和 11 x64 VM 上分别验证。仅复制 target/release/examples/probe.exe 到无源码、无 WDK、无资源目录的机器。以下用交付文件名，保持交互桌面活动，不碰物理键盘。

~~~powershell
./vhkc-test.exe absent
./vhkc-test.exe uninstall
./vhkc-test.exe install
./vhkc-test.exe install
./vhkc-test.exe
./vhkc-test.exe transport
./vhkc-test.exe keys
./vhkc-test.exe recover
./vhkc-test.exe uninstall
./vhkc-test.exe absent
./vhkc-test.exe install
./vhkc-test.exe uninstall
~~~

keys 检查独占、拒绝活动卸载、Shift 与 F13–F18、重复操作、溢出和释放，使用 GetAsyncKeyState 检查桌面键态。recover 的子进程确认 Shift 按下后跳过析构退出，父进程验证释放和重连。按键测试会影响当前桌面。另在测试 VM 中用 cargo test --test api lifecycle -- --ignored 串行检查重复安装与卸载。遇到重启提示应先重启后复查。

负向测试包括普通权限安装、未受信任证书安装、仅暂存驱动包、测试驱动 ABI 改为 2 后与原客户端握手、控制器活动期间睡眠及唤醒、设备移除和重连。检查其他键盘不受影响，退出和恢复后无残留键。不要在宿主机运行这些测试。

### 本次记录

Windows Server 2025 x64 虚拟机上已通过 C 状态机测试、Rust 键值与错误映射、协议版本拒绝、未安装创建失败、空卸载、普通权限拒绝和管理员签名拒绝。InfVerif、Inf2Cat 成功，SYS 和 CAT 已测试签名。重启后的测试 VM 已启用测试签名。原 LLD 产物加载失败（Code 39，0xC0000018）。改用 Microsoft LINK 并更新链接参数后，驱动服务 RUNNING，VHF 键盘状态 OK，协议 1。未单独定位到某一个链接选项。

* 已通过仅暂存 Staged、首次安装、重复安装、两轮生命周期、PnP 设备重启、卸载后 Absent。将 EXE 单独复制到空目录后也能安装、控制与卸载。此机器仍装有构建工具，未在全新无工具机器验证。
* transport 测试实际通过了驱动的 6KRO、修饰键、重复按键、独占、活动卸载拒绝、清空和重连。子进程持有 F19 时跳过析构退出，父进程确认所有权释放，再按下六个不同的普通键，验证原键不再占位。cargo test --lib kernel_validation -- --ignored 在安装后直接向驱动验证了错误长度、协议版本、非法键值、非法操作、第二句柄认领与越权控制拒绝。
* RDP 会话 2 的 keys 和 recover 均未观测到左 Shift，控制台为会话 1。尚不能确定原因或确认桌面输入。请在已登录的本地控制台独立运行这两项。powercfg /a 显示此 VM 不支持待机和休眠。PnP 重启不等同于睡眠恢复。Windows 10/11 仍待验收。
* 测试结束已卸载设备和包并移除本轮临时信任。最终测试证书指纹为 3DD038FE95FC90508E6AF20B26F94B9347A4AE96，先前的证书不能验证这个版本。仅在授权测试 VM 上按上文 Microsoft 流程使用资产目录中的 test.cer。测试版不适用于生产环境。

## Microsoft 参考资料

[KMDF 锁](https://learn.microsoft.com/windows-hardware/drivers/wdf/using-framework-locks) · [VHF](https://learn.microsoft.com/windows-hardware/drivers/hid/virtual-hid-framework--vhf-) · [HID 键盘](https://learn.microsoft.com/windows-hardware/drivers/hid/keyboard-and-mouse-hid-client-drivers) · [SetupCopyOEMInfW](https://learn.microsoft.com/windows/win32/api/setupapi/nf-setupapi-setupcopyoeminfw) · [DiInstallDevice](https://learn.microsoft.com/windows/win32/api/newdev/nf-newdev-diinstalldevice) · [驱动签名](https://learn.microsoft.com/windows-hardware/drivers/install/driver-signing)
