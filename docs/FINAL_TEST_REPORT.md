# VHKC 最终测试报告 · Windows Server 2025

2026-12-22 02:42–03:05（UTC+8） · Tencent Cloud CVM · Windows Server 2025 Datacenter x64，Build 26100 · 本地控制台会话 1 · 英文 US 布局

**本机驱动加载和桌面输入通过，卸载清理存在缺陷。** 首次启动驱动和 PnP 设备重启后，VHKC 均在空白记事本中输入了完整的 `hello vhkc`。两次均通过 `WM_GETTEXT` 独立读回并逐字核对。本次结果仅覆盖这台服务器，Windows 10 和 Windows 11 尚未验收。

## 测试结果

| 项目 | 结果 | 证据 |
|---|---|---|
| 源码与测试包 | 通过 | 常规 Rust 测试 3 项通过、3 项默认忽略。C 状态机测试退出 0。测试包哈希及 SYS、INF、CAT 嵌入检查通过。 |
| A–B 环境与初始状态 | 通过 | 管理员权限，初始状态 Absent，创建控制器返回 NotInstalled，空卸载返回 Complete。 |
| C 安装及设备树 | 通过 | 启用测试签名并重启后服务 RUNNING，驱动 1.0、协议 1、busy=false。根设备及 VHF HID 状态 OK，重复安装返回 Complete。 |
| D 独占与六键无冲 | 通过 | transport 两次退出 0，覆盖独占、占用时拒绝卸载、重复按键、第七键溢出及异常退出后重新认领。 |
| E–F 桌面键态与恢复 | 通过 | keys、recover 各两次退出 0。直接观测左 Shift、F13、F18，验证进程异常退出后 Shift 释放。F14–F17 未逐键观测。 |
| G–H 实际输入与设备重启 | 通过 | 仅重启本次创建的根设备，重新进入 Ready 后复测 D–G，两次输入测试均退出 0，读回内容均为小写 `hello vhkc`，无多余字符。 |
| I 睡眠唤醒 | 跳过 | 主机不支持睡眠，未覆盖跨睡眠句柄。 |
| J 卸载与重装 | 部分通过 | 两次卸载均返回 Complete，探针均确认 Absent，重装后 Ready。末次卸载残留服务。 |
| K 独立发行 | 未验证 | 测试机有源码，未在无源码、无 WDK 的干净环境验证。 |
| L 负向测试 | 部分通过 | 未信任时安装按预期返回 0x800B0109。导入证书后、首次重启前设备报告 Code 52。重启后单独运行 kernel_validation 通过。未测非管理员安装。 |
| M 清理 | 部分通过 | 手动清理后服务不存在。启动配置已恢复，尚未验证重启后测试签名关闭。 |

## 卸载缺陷与最终状态

末次卸载后，探针报告 Absent，系统驱动目录中已无 vhkc.sys，驱动存储枚举未找到 vhkc。但 `sc.exe query vhkc` 仍显示 STOPPED，退出码 31，服务配置为 DISABLED。预期卸载完成后服务不存在。此次仅确认一次残留，未确定根因。

手动执行 `sc.exe delete vhkc` 成功，复查返回 1060。已从本机 Root 和 TrustedPublisher 移除测试证书，删除本次添加的 testsigning 启动项设置。仍需重启并复核运行时策略。未修改驱动或控制器源码。

## 测试版本

- Git 提交 `4633d84933a87b5a7e6b404ebf9e5890aa724bc2`
- vhkc-test.exe SHA-256 `284CFDE8833DD1A88A37FF628C25673CB83C93F52D9625C2F3A7EE4A2BF33802`
- vhkc.sys SHA-256 `495843E8AB72917368D32E29FF41AA24B8E34274FE2F946A3E5BCFBEFB0644AC`
- 测试证书指纹 `3DD038FE95FC90508E6AF20B26F94B9347A4AE96`
