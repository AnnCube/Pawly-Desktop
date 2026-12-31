# Pawly

**简体中文** · [English](README.en.md)

**[下载 Windows 64 位安装包（v0.2.0）](https://github.com/AnnCube/Pawly-Desktop/releases/download/v0.2.0/Pawly-0.2.0-Windows-x64-Setup.exe)** · **[下载 macOS DMG（通用预览版）](https://github.com/AnnCube/Pawly-Desktop/releases/download/v0.2.0-macos.1/Pawly-0.2.0-macOS-universal.dmg)** · **[下载 Fedora 44 RPM（x86_64 预览版）](https://github.com/AnnCube/Pawly-Desktop/releases/download/v0.2.0-fedora.1/pawly-0.2.0-1.fc44.x86_64.rpm)** · [查看所有版本](https://github.com/AnnCube/Pawly-Desktop/releases)

一只住在桌面上的 3D 猫咪。你移动鼠标时，它会追着光标跑，急转弯时还会滑一小段。你停下来打字时，它会自己溜达、洗脸，偶尔把毛线球拨得老远。

Pawly is a customizable 3D desktop cat built with Rust and wgpu. It chases your cursor, plays with toys and wanders off for a nap.

[运行与设置](rust/desktop/README.md) · [Rust 引擎](rust/README.md)

![焦糖画家追着发条老鼠光标跑，急转时滑出一小段再回头追](docs/pawly-chase.gif)

## 在 Windows 上运行

### 使用安装包

安装包尚未签名，Windows 可能提示未知发布者。可在 [v0.2.0 发布页](https://github.com/AnnCube/Pawly-Desktop/releases/tag/v0.2.0) 查看 SHA-256 校验值。

从托盘退出正在运行的 Pawly，双击 `Pawly-0.2.0-Windows-x64-Setup.exe`。安装向导会在当前用户的 `%LOCALAPPDATA%\Programs\Pawly` 下安装程序，创建开始菜单入口，也可以勾选桌面快捷方式。安装后从开始菜单打开 Pawly。

升级时先从托盘退出，再运行新版安装包。在 Windows 的「设置 → 应用」中卸载 Pawly 会保留个人设置和样式。使用便携版时，直接运行 `Pawly.exe` 即可。

### 从源码运行

从源码运行需要 Git、Rust 稳定版和 Visual Studio C++ 生成工具。在 PowerShell 中执行以下命令，首次编译会下载依赖。请克隆完整仓库，编译时会用到根目录的语言和音效文件。

```powershell
git clone https://github.com/AnnCube/Pawly-Desktop.git
cd Pawly-Desktop/rust/desktop
cargo run --release --locked
```

关闭设置窗口后，猫咪会留在桌面上。单击托盘图标可以重新打开设置，右键菜单可退出程序。按 **Ctrl + Alt + Shift + C** 可隐藏或显示猫咪。

### 生成 Windows 安装包

使用 x64 Windows MSVC Rust 工具链和 NSIS 3（已验证 3.13）。将 `makensis.exe` 加入 PATH 后，在仓库根目录运行 `.\installer\build.ps1`。也可通过 `-MakeNSIS` 指定编译器完整路径。脚本从桌面项目读取版本号，构建发布版并将安装包写入 `out\`。

## 在 macOS 上运行（预览版）

**[下载 macOS DMG（通用预览版）](https://github.com/AnnCube/Pawly-Desktop/releases/download/v0.2.0-macos.1/Pawly-0.2.0-macOS-universal.dmg)**

通用安装包面向支持 Metal 的 Apple Silicon 和 Intel Mac，最低目标版本为 macOS 12。预览版使用临时签名，未经 Apple 公证，macOS 可能阻止打开。可在[发布页](https://github.com/AnnCube/Pawly-Desktop/releases/tag/v0.2.0-macos.1)核对 SHA-256，也可[从源码构建](rust/desktop/README.md#macos)。

1. 打开 `Pawly-0.2.0-macOS-universal.dmg`，将 Pawly 拖入「应用程序」。推出磁盘映像，再从「应用程序」启动 Pawly。
2. 点击菜单栏的肉垫图标，可以打开设置、切换样式、投放毛线球或退出。关闭设置窗口后猫咪会继续运行。按 **Control + Option + Shift + C** 显示或隐藏猫咪。
3. 如果滚轮、触控板滚动或快捷键没有反应，请检查系统隐私设置里 Pawly 的「输入监控」权限，然后重启 Pawly。打字检测只使用按键事件计数，不记录输入内容。

## 在 Fedora 44 上运行（预览版）

**[下载 Fedora 44 RPM（x86_64 预览版）](https://github.com/AnnCube/Pawly-Desktop/releases/download/v0.2.0-fedora.1/pawly-0.2.0-1.fc44.x86_64.rpm)**

适用于 GNOME 50 + Wayland。未签名的 RPM 包含 Pawly 和 GNOME Shell 扩展，也可[从源码构建](rust/desktop/README.md#fedora-44)。在下载目录运行第一条命令，与[发布页](https://github.com/AnnCube/Pawly-Desktop/releases/tag/v0.2.0-fedora.1)上的 SHA-256 核对一致后，再执行第二条命令安装。

```bash
sha256sum pawly-0.2.0-1.fc44.x86_64.rpm
sudo dnf install ./pawly-0.2.0-1.fc44.x86_64.rpm
```

**注销并重新登录**，再执行 `gnome-extensions enable pawly@anncube.github.io`。也可以在「扩展」应用中开启 Pawly。退出活动概览后即可看到猫咪。点击顶栏肉垫打开设置、投放毛线球或暂停桌宠。启用扩展后，登录时会自动启动。

扩展读取指针位置、鼠标按键、滚动和空闲时间，不读取键入内容。Wayland 版保留系统光标，用顶栏菜单代替全局快捷键，不响应系统音量变化。点击和滚动互动取决于 Shell 收到的事件。下文的托盘、光标替换和快捷键说明适用于 Windows。

## 和猫咪玩

**新版小睡（尚未发布）**　默认情况下，猫咪每次随机睡 20～60 秒。即使鼠标一直没动，它也会自己醒来，伸个懒腰，再继续闲逛。醒来后会重新计时，避免马上又睡着。如果你在「玩耍与休息」里自定义了小睡时长，猫咪仍按你的设置睡觉。

| 橘子酱拨毛线球 | 抹茶团子洗脸 | 紫藤花雾扑羽毛 |
| :---: | :---: | :---: |
| ![橘猫交替伸出前爪拨动毛线球](docs/pawly-yarn.gif) | ![抹茶团子闭上眼睛，抬起爪子擦脸](docs/pawly-wash.gif) | ![紫藤花雾伸爪去够晃动的羽毛](docs/pawly-feather.gif) |

想看自己的猫咪做这些动作？在设置右侧的「动作预览」里点「毛线球」「洗脸」或「羽毛」，拖动猫咪还能换个角度看。

| 想做什么 | 怎么操作 |
| --- | --- |
| 让猫咪追光标 | 打开顶部的「跟随光标」。等它追到身边再点击，够得着时它才会拍爪。 |
| 把猫咪放到桌角 | 关闭「跟随光标」，按住猫咪拖动。松手后它会摇摇头，再自己活动。 |
| 扔一个毛线球 | 点「投放毛线球」，拖动球再松手。猫咪会找机会跑过去左右拨球，右键点击球可收回。 |
| 看它自己玩 | 在「玩耍与休息」里选择玩具，调整闲逛、舔爪、洗脸和睡觉等行为的概率与时长。 |
| 看猫咪打滚 | 开启跟随后滚动鼠标滚轮。在「滚轮与眩晕」里调整滚动速度、眩晕圈数和恢复时间。 |

## 调出喜欢的跟随节奏

在「追赶与活动」里，**开始追赶距离**决定猫咪什么时候起跑，**停止追赶距离**决定它追到多近才停下。两项默认均为 72 像素，实际距离随猫咪大小缩放。

例如，把开始距离调到 **180 像素**，停止距离调到 **48 像素**。这样，在附近小幅移动鼠标时，猫咪会留在原地。等光标走远，它才会跑过来，最后停在光标旁边。停止距离不能超过开始距离，设得太远也可能让它够不到点击位置。

![追赶与活动设置，包含速度、刹车距离、起跑和停止距离以及自由活动等待时间](docs/pawly-motion.png)

## 换个模样，听听它的声音

![Pawly 样式库，选中焦糖画家，右侧可旋转预览猫咪和试播动作](docs/pawly-styles.png)

- **样式库**提供 25 套预设。选一套喜欢的再编辑，修改会存进「我的样式」，原预设仍然保留。
- **外观**支持 21 处毛色调整，可分别设置左右眼和瞳孔的颜色，还能给鼻子、肉垫配色。头顶、颈部、双耳和尾巴最多可同时佩戴五件配饰。
- **猫咪叫声**里可以试听 8 种叫声，给点击、拎起、拖动和放下分别选声音，也能随机播放。猫咪睡着后还有呼噜声。
- **光标样式**可以保留系统箭头，也可以换成发条老鼠、羽毛或毛绒小鱼。

## 平台与版本

Windows 桌面版已运行验证。Fedora 44 版已在 GNOME 50 虚拟 Wayland 桌面验证跟随、毛线球和设置窗口。其他 Wayland 桌面暂未适配。macOS 预览版仍需在实体 Mac 上验证交互。平台差异和测试命令见 [Pawly 桌面版说明](rust/desktop/README.md)。

## 致谢

Pawly 源自 [Cat Cursor](https://github.com/brocketdesign/cat-cursor)，创意灵感来自 [bitan paul](https://x.com/bitan_builds/status/2136065279038029899)。感谢原作者和翻译贡献者。
