# 更新日志

## 2.0.1

上游基线为 [Rust v2.0.5](https://github.com/linyusenzz/HDRImageViewer/releases/tag/v2.0.5)，提交 `bc0e842fb9de18a57d38ba06e21c356435574c90`。

- 新增鼠标左键双击 100% 缩放与恢复，支持单图和双图对比。两个方向均沿用原版缩放动画，尊重 Windows 动画设置。可在设置中切回双击适应窗口。
- 详情侧栏默认只展开「文件」和「EXIF」，翻图和重启后恢复各分组上次的展开状态。
- 程序显示为 HDR Image Viewer+，使用独立的 `%LOCALAPPDATA%\HDRImageViewerPlus` 配置目录和版本号。
- 沿用 F11 全屏、Alt+Enter 文件详情和上游快捷键自定义。
- 修复 D3D11 软件渲染（WARP）下缩放缓存大图时临时预览局部透明的问题。仅调整原图重新载入期间的采样坐标，保留原有 HDR 色彩映射、分析和导出逻辑。
- 日常编译、调试及自动化测试在本地完成。正式打包时手动运行 Windows x64 GitHub Actions，独立测试、构建并校验便携 ZIP。
