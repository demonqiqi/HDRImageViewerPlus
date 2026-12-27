# HDR Image Viewer Plus

**HDR Image Viewer+** 是 [LinYuSen 的 HDR Image Viewer](https://github.com/linyusenzz/HDRImageViewer) 的个人 Fork。Plus 2.0.1 基于上游 [Rust 正式版 v2.0.5](https://github.com/linyusenzz/HDRImageViewer/releases/tag/v2.0.5)，沿用 WinUI 3 界面、D3D11 HDR 渲染、格式支持、分析与导出功能。

## 运行便携版

1. 使用 Windows 11 24H2 或更新版本（x64），并安装 [Windows App Runtime 2.x](https://learn.microsoft.com/zh-cn/windows/apps/windows-app-sdk/downloads) x64 版，至少 2.6.4。
2. 完整解压 `HDRImageViewerPlus-2.0.1-win-x64-portable.zip`，保留 `encoders` 目录。
3. 运行 `HDRImageViewerPlus.exe`。在支持 HDR 的显示器上开启 Windows HDR 后，可检查 HDR 显示效果。

## Plus 功能

- **双击缩放**。鼠标左键双击画面，围绕指针平滑缩放至 100% 原始像素，再次双击平滑恢复缩放与浏览位置。单图和双图对比均跟随 Windows 动画效果设置。可在「设置」→「交互」关闭「鼠标双击切换至 100%」，恢复双击适应窗口。
- **详情侧栏**。默认展开「文件」和「EXIF」，收起「HDR 信息」「动态照片」「显示模式」和「诊断」。手动调整后，各分组在翻图和重启时都会保留上次的状态。
- **独立配置**。默认配置写入 `%LOCALAPPDATA%\HDRImageViewerPlus\viewer.ini`，本地照片整理记录也位于该目录。
- **快捷键**。F11 全屏，Alt+Enter 打开文件详情，Ctrl+Enter 进入纯净看图，C 切换双图对比。原有快捷键及自定义入口均位于原来的位置。

完整操作见[便携版说明](rust/README.txt)。完整格式、功能及快捷键见[上游 v2.0.5 使用说明](https://github.com/linyusenzz/HDRImageViewer/tree/v2.0.5/rust)。

## 开发

`plus` 是日常开发分支，按上游 Rust 稳定发布标签更新。日常编写代码、编译调试、自动化测试和提交都在本地完成，见 [Rust 开发说明](rust/README.md)。推送用于备份源码。正式构建时从 GitHub Actions 手动运行 Windows x64 工作流，独立测试并生成、校验便携 ZIP。下载的 ZIP 放在 `artifacts/`。

版本对应关系见 [CHANGELOG.md](CHANGELOG.md)，维护规范见 [AGENTS.md](AGENTS.md)。

## 署名与许可证

原作者为 LinYuSen，项目按 [GPLv3 或后续版本](LICENSE) 授权。原作者和贡献者的提交历史保留在 Git 中。随包组件适用各自的许可，见[第三方组件声明](THIRD_PARTY_NOTICES.md)。
