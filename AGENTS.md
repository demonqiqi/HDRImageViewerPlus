# HDR Image Viewer Plus 维护规范

## 项目范围

- 程序显示名为 HDR Image Viewer+。目标为 Windows 11 x64，发行形式为绿色便携 ZIP。
- 以原作者 [`linyusenzz/HDRImageViewer`](https://github.com/linyusenzz/HDRImageViewer) 的 Rust 正式发布为基线。首版 Plus 2.0.1 对应上游 `v2.0.5`。
- 工作区根目录就是 Git 根目录。Rust 工程在 `rust/`。保留构建必需的共享资源、原生 OpenEXR 桥接、编解码流程、上游署名和许可证。
- 保留上游界面、HDR 渲染、功能和快捷键自定义。Plus 范围为鼠标双击缩放、详情侧栏分组记忆及独立程序身份。F11 全屏，Alt+Enter 文件详情，不添加 Enter 全屏。

## Git 与文件

- GitHub 使用关联上游的 Fork，`origin` 指向 `demonqiqi/HDRImageViewerPlus`，`upstream` 指向原作者。`plus` 是唯一的日常开发分支及默认分支。
- 个人增强按功能独立提交。默认只同步明确选择的 Rust 稳定标签，避免自动同步分支最新提交。
- 每次远程推送、删除仓库和发布 Release 前都需要用户确认。日常沟通使用简体中文。
- 源码与维护文件保存在项目根目录和原有子目录内。避免引入旧 C# 工程、Plus 1.0 代码、重复源码、备份及历史版本目录。
- 便携 ZIP 放在 `artifacts/`。产物、缓存、临时文件和日志不进入 Git。用完清理临时工作文件。新增辅助 CMD、BAT 或 PowerShell 脚本前先说明用途。

## 构建与验证

- 日常使用 GitHub Actions 在 Windows x64 编译和运行 Rust 测试。复用 `.github/actions/build-codecs` 和 `rust/package-preview.ps1 -Release`。
- 沿用 `rust/Cargo.lock`、`eng/codecs.lock.json`、上游的原生库与 ZIP 完整性校验。ZIP 的版本来自 Cargo，须与 PE 版本一致。
- 本机暂不安装 Rust、Visual Studio 或 Windows SDK。实际运行和 HDR 视觉验收由用户执行。
- Actions 产物用于测试和下载。创建 GitHub Release 需要用户单独确认。

## 更新上游

1. 阅读新稳定版的变更，在 `CHANGELOG.md` 记录所选版本和提交。
2. 检查上游是否已实现 Plus 功能，去掉重复的补丁。
3. 合并该标签，保留仍需要的增强并检查冲突、快捷键和已有配置。
4. 更新 Plus 版本和更新日志，通过 Actions 测试、构建并校验便携 ZIP。
