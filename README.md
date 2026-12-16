# PixelPerch Lite Glass

一个免费的 Windows 11 灵动岛与 Dock。基于 [Rover1218 的 PixelPerch 1.3.0](https://github.com/Rover1218/PixelPerch/tree/1a185647ab010a7fdb2444cc28c166a5509524a5) 的独立定制版本，不是官方版本；按原项目的 MIT 许可证开放源码，不安装也不依赖 Windhawk。

## 相比原版

- 保留截图、文件转换、文件架、剪贴板历史、快捷控制、Dock、托盘、图标缩放和展开／收起动画。Dock 新增可辨认的「显示桌面」图标，采用 Windows 自带的显示／恢复桌面行为。
- 移除 PixelPerch 自有 AI、日历与提醒、待办、笔记、组件、壁纸图库／轮换、内置任务管理器、屏幕时间、资源管理器的空格预览、音乐面板、系统通知镜像和内部搜索。相关功能的启动入口、热键及后台监听已移除，不是只藏掉图标。保留 Windows 自身的搜索、通知、任务管理器和桌面壁纸。
- Dock、隐藏托盘图标弹窗和顶部灵动岛使用 Windows 原生玻璃。Dock 保留双层模糊和细边，浅色背景下系统图标使用深色与细亮边；托盘浮层减轻染色和模糊，保留图标、适度圆角和点击范围。顶部工具页重整截图、转换文件卡片的对比和边线。
- 没有新增桌面截图轮询、自定义像素着色器或渲染线程。Windows 合成器处理模糊和动画；图形成本仍会随透明效果、显示设置和机器而变化。

## 构建与试用

安装 Rust stable（MSVC）与 Visual Studio Build Tools 的 C++ 工具和 Windows SDK，在 Windows x64 打开项目目录：

```powershell
cargo +stable-x86_64-pc-windows-msvc build --locked --release
cargo +stable-x86_64-pc-windows-msvc test --locked
```

可执行文件为 `target\release\pixelperch.exe`。想试用的话，从单独目录运行，不要直接替换其他安装；先正常退出正在运行的官方版或旧定制版，因为两者沿用了同一单实例行为。Windows「透明效果」开启时才能看到原生背景模糊。该仓库不提供 Microsoft Store 发布流程。

如需避免回到官方版本，在第一次运行前，将下方试用配置保存为可执行文件旁的 `data\config.toml`。这是示例，不要把现有配置文件整体覆盖：

```toml
[general]
updates = false
start_with_windows = false

[island]
liquid_glass = true

[taskbar]
enabled = true
liquid_glass = true
```

定制版目前没有自己的签名更新源。其兼容代码默认仍指向 PixelPerch 上游，建议保持自动检查关闭、不点「检查更新」，改为手动核对这个仓库的版本。需要隐藏 Dock 专用麦克风、网络按钮时，在 `[taskbar]` 下设置 `mic = false` 和 `network = false`；这不会关闭 Windows 的麦克风或网络。应用可随系统启动，按需改 `start_with_windows`。

## 性能说明

删减了不再需要的功能、监听及常驻任务；原生玻璃不是零成本。内存和 GPU 应在同一台机器、同一显示设置、同一使用状态下比较；不同机器结果不一定相同。未把 EXE 文件体积或某一个任务管理器截图当成可推广的内存降幅，见 [测量口径](docs/performance.md)。

### 一台 Windows 11 x64 笔记本的短时观测

| 版本 | 两个进程的工作集之和 | 两个进程的私有提交量之和 |
| --- | ---: | ---: |
| 官方 1.3.0（历史观测） | 约 311.4 MiB | 约 119.15 MiB |
| 此分支的上一版 R3（5 次采样，间隔 2 秒） | 约 104.44 MiB | 约 51.80 MiB |
| 本仓库 R4 | 暂无实机对照读数 | 暂无实机对照读数 |

两次都计入主程序和守护进程。历史样本的工作集相差约 **207 MiB**，私有提交量相差约 **67 MiB**；未控制运行时长、窗口状态及其他条件，不能把这个差值归因于某个开关，也不是 R4 的承诺降幅。工作集相加可能重复计入共享页；GPU／DWM 占用未统计。

## 引用和许可证

- 原项目：[Rover1218/PixelPerch，提交 1a185647ab010a7fdb2444cc28c166a5509524a5](https://github.com/Rover1218/PixelPerch/tree/1a185647ab010a7fdb2444cc28c166a5509524a5)，MIT。原 LICENSE 与版权声明保留。
- 视觉参考：[mohsinhasanpc 的 LiquidGlass2](https://github.com/ramensoftware/windows-11-taskbar-styling-guide/blob/main/Themes/LiquidGlass2/README.md)。参考公开的模糊、染色、边缘设计；原主题面向深色模式，当前版在独立窗口上为浅色背景做了适配。使用独立 Rust 实现，不包含主题的截图、XAML、插件代码或二进制文件，不声称与原主题逐像素相同。
- 技术参考：[m417z 的 Windows 11 Taskbar Styler](https://github.com/ramensoftware/windhawk-mods/blob/main/mods/windows-11-taskbar-styler.wh.cpp) 对 Windows 效果的用法，以及微软的 [WinRT Composition 背景画笔](https://learn.microsoft.com/en-us/uwp/api/windows.ui.composition.compositor.createhostbackdropbrush) 和 [Direct2D 色彩矩阵](https://learn.microsoft.com/en-us/windows/win32/direct2d/color-matrix) 文档。Styler 源码声明 GPLv3，本仓库没有并入或运行该源码，也没有依赖 Windhawk。Rust 依赖见 [Cargo.lock](Cargo.lock) 与 [第三方说明](THIRD_PARTY_NOTICES.md)。
