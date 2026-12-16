# PixelPerch Lite Glass

**简体中文** · [English](README.en.md)

一个免费的 Windows 11 灵动岛与 Dock。基于 [Rover1218 的 PixelPerch 1.3.0](https://github.com/Rover1218/PixelPerch/tree/1a185647ab010a7fdb2444cc28c166a5509524a5) 的独立定制版本，不是官方版本；按原项目的 MIT 许可证开放源码，不安装也不依赖 Windhawk。

## 改动清单

### 删除

- AI 快捷入口
- 日历与提醒
- 待办
- 笔记
- 组件面板
- 壁纸图库与每日轮换
- 应用内任务管理器
- 屏幕使用时间统计
- 资源管理器的空格文件预览
- 音乐控制面板
- Windows 通知镜像
- 应用内搜索

对应功能的后台监听和热键一并移除。Windows 自带的搜索、通知、任务管理器和壁纸不受影响。

### 新增

- Dock 的「显示桌面」按钮：单击显示桌面，再点一次恢复窗口。
- Dock 的原生玻璃背景：主体轻模糊、内圈较强模糊和细亮边。
- 隐藏托盘图标弹窗的玻璃背景。
- 顶部灵动岛的玻璃背景。

### 优化

- 浅底 Dock 系统图标用深色，保留现有第三方应用图标。
- 托盘浮层减轻染色和模糊，并收小圆角。
- 调整截图与转换文件两张卡片的对比和边线。
- 保留图标缩放、展开和收起动画。
- 复用 Windows 合成器，不增加后台截屏、着色器或渲染线程。
- 可以单独隐藏 Dock 的网络与麦克风按钮，不关闭 Windows 设备或服务。

**保留功能：** 截图、文件转换、文件架、剪贴板历史、快捷控制、Dock 和托盘。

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
