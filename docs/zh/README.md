# PixelPerch Lite 简体中文

[English](https://github.com/BohaoFU/PixelPerch-Lite/tree/main) · **简体中文**

免费、MIT 开源的 Windows 11 Dock 和顶部灵动岛。基于 [PixelPerch 1.3.0](https://github.com/Rover1218/PixelPerch/tree/1a185647ab010a7fdb2444cc28c166a5509524a5) 的独立精简版，只保留常用控件，不依赖 Windhawk。

## R7 界面演示

Dock 和顶部横条由 R7 在 Windows 上离屏绘制，使用合成玻璃背景和示例图标。展开的工具面板是界面示意图。所有配图都未截取个人桌面。

**底部 Dock**

![带电量、24 小时时钟和显示桌面的 Dock](../images/r7-dock.png)

**顶部细横条**

![窗口顶部的细玻璃横条](../images/r7-strip.png)

**展开后的工具面板**

![半透明的屏幕截图和转换文件卡片](../images/r7-tools.png)

## 删除

- 删除内置 AI、日历和提醒、待办、笔记及组件。
- 删除壁纸图库和轮换、内置任务管理器、屏幕时间及资源管理器空格预览。
- 删除音乐、通知镜像及应用自带搜索和索引。Windows 自带功能不受影响。
- 删除 Dock 上的喇叭图标和顶部横条的时钟。Windows 音量键、亮度键照常使用。
- 取消顶部自动弹窗和悬停展开，点一下才打开。
- 精简仅有一项的「行为」页和侧栏重复的支持入口；关闭延时移到「常规」，支持链接仍在「关于」。

## 新增

- Dock 加了「显示桌面」按钮，可像 Win+D 一样显示或恢复窗口。
- 底部新增长度固定的 24 小时时钟，并重绘电池图标，保留电量填充、百分比和充电标记。
- 默认横条点击区从 120 × 6 扩大到 144 × 16 逻辑像素，横条外观和展开面板尺寸不变。

## 优化

- 关闭 Dock 自动隐藏且不允许窗口叠放时，PixelPerch 会核对 Windows 是否实际预留了 Dock 空间，必要时补上留白，避免挡住最大化窗口的底部内容。
- Dock、托盘浮层、顶部横条和工具面板用 Windows 原生合成背景。降低染色、增强细亮边，后面的内容更容易透出来，不是苹果系统的原生折射。
- 针对开始菜单和 Windows 搜索互切时首次点击只关弹层的问题，Dock 在这两个系统窗口打开时保持按钮可点击，不抢焦点，并处理系统临时换窗口的情况。搜索 → 开始已经实机确认。开始 → 搜索会检查是否打开，在没有新输入或焦点变化时最多补试一次。9 项逻辑测试通过，反向补丁仍待实机复测。
- 开始菜单图标默认使用清透的 Windows 蓝，也可切回主题强调色。
- 音量和亮度滑块、选中快捷控件、Dock 当前应用指示器和剪贴板链接卡片统一用蓝色。
- 设置页使用 Windows 原生亚克力；透明效果不可用时保留清晰可读的背景。
- Dock 可单独隐藏麦克风和网络图标，不会关闭系统设备。
- 仓库的标准构建不轮询也不下载上游安装包；点「检查更新」会打开本仓库的发布页。

## 构建与试用

在 Windows 11 x64 安装 Rust stable 和包含 C++、Windows SDK 的 Visual Studio Build Tools：

```powershell
cargo +stable-x86_64-pc-windows-msvc build --locked --release
cargo +stable-x86_64-pc-windows-msvc test --locked
```

构建产物为 `target\release\pixelperch.exe`。请先退出正在运行的 PixelPerch，再从单独目录试用；可在应用设置里启用 Dock。在 **Windows 设置 → 个性化 → 颜色** 开启「透明效果」。不需要应用商店安装包，也不收费。

## 内存说明

| 同一台 Windows 11 x64 笔记本 | 工作集之和 | 私有提交量之和 |
| --- | ---: | ---: |
| 官方 1.3.0，历史观测 | 311.4 MiB | 119.15 MiB |
| 较早的精简版 R3，间隔 2 秒采样 5 次 | 104.44 MiB | 51.80 MiB |
| R7 / R8 | 暂无同条件测量 | 暂无同条件测量 |

历史样本相差约 **207 MiB 工作集、67 MiB 私有提交量**，均计入主程序和守护进程，但未控制全部变量。工作集相加也可能重复统计共享页。这不是 R7 或 R8 的实际降幅，GPU 和 DWM 未统计。参见[测量口径](../performance.md)。

## 引用和许可证

- 原项目：[Rover1218 / PixelPerch](https://github.com/Rover1218/PixelPerch)，保留原 [MIT 许可证](../../LICENSE)和版权声明。
- 视觉参考：[mohsinhasanpc 的 LiquidGlass2](https://github.com/ramensoftware/windows-11-taskbar-styling-guide/blob/main/Themes/LiquidGlass2/README.md)。
- 技术参考：[m417z 的 Windows 11 Taskbar Styler](https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-taskbar-styler.wh.cpp)及[微软 WinRT Composition 文档](https://learn.microsoft.com/en-us/uwp/api/windows.ui.composition.compositor.createhostbackdropbrush)。玻璃用独立 Rust 实现，没有打包或运行 Windhawk、Taskbar Styler 代码。见[第三方说明](../../THIRD_PARTY_NOTICES.md)。
