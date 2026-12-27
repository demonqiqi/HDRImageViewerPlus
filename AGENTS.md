# HDR Image Viewer Plus 维护规范

## 项目范围

- 程序显示名为 HDR Image Viewer+。目标为 Windows 11 x64，发行形式为绿色便携 ZIP。
- 以原作者 [`linyusenzz/HDRImageViewer`](https://github.com/linyusenzz/HDRImageViewer) 的 Rust 正式发布为基线。首版 Plus 2.0.1 对应上游 `v2.0.5`。
- 工作区根目录就是 Git 根目录。Rust 工程在 `rust/`。保留构建必需的共享资源、原生 OpenEXR 桥接、编解码流程、上游署名和许可证。
- 保留上游界面、HDR 渲染、功能和快捷键自定义。Plus 范围为鼠标双击缩放、详情侧栏分组记忆及独立程序身份。F11 全屏，Alt+Enter 文件详情，不添加 Enter 全屏。
- 详情侧栏默认只展开「文件」和「EXIF」，其余分组收起。已有分组状态优先，翻图和重启均保留用户选择。

## Git 与文件

- GitHub 使用关联上游的 Fork，`origin` 指向 `demonqiqi/HDRImageViewerPlus`，`upstream` 指向原作者。`plus` 是唯一的日常开发分支及默认分支。
- 编写代码、调试、测试和 Git 提交均在本地完成。个人增强按功能独立提交。GitHub 用于远程备份、获取上游更新和正式构建。默认只同步明确选择的 Rust 稳定标签，避免自动同步分支最新提交。
- 每次远程推送、删除仓库和发布 Release 前都需要用户确认。日常沟通使用简体中文。
- 源码与维护文件保存在项目根目录和原有子目录内。避免引入旧 C# 工程、Plus 1.0 代码、重复源码、备份及历史版本目录。
- 便携 ZIP 放在 `artifacts/`。产物、缓存、临时文件和日志不进入 Git。用完清理临时工作文件。新增辅助 CMD、BAT 或 PowerShell 脚本前先说明用途。

## 构建与验证

- 本地使用 Windows x64、Rust stable MSVC、Visual Studio Build Tools 和 Windows SDK。从仓库根目录运行 `cargo build --locked --manifest-path rust/Cargo.toml`。先跑针对改动的测试，再执行 `cargo test --locked --release --manifest-path rust/Cargo.toml`。测试进程的 `HDR_VIEWER_SETTINGS_DIR` 指向 `rust/target/plus-test-settings`，保护日常配置。
- 本地可复用同一上游正式版的 x64 编解码库，核对发布包 SHA-256 和 `eng/codecs.lock.json`。开发依赖放入忽略的 `external/encoders/x64` 和 `native/HdrImageViewer.Native/build/x64/Release`。修改 HLSL 时按 `rust/build.ps1` 的参数同步更新对应的内嵌 CSO，避免重编无关着色器。
- 日常推送不自动运行 Actions。正式构建时在已确认推送的 `plus` 提交上手动触发 GitHub Actions，独立运行完整默认测试、编译和打包。复用 `.github/actions/build-codecs` 和 `rust/package-preview.ps1 -Release`。
- 沿用 `rust/Cargo.lock`、`eng/codecs.lock.json`、上游的原生库与 ZIP 完整性校验。ZIP 的版本来自 Cargo，须与 PE 版本一致。
- 实际启动查看器、交互操作和 HDR 视觉验收由用户执行。自动化测试结果与用户验收分开记录。
- Actions 产物用于测试和下载。创建 GitHub Release 需要用户单独确认。

## 更新上游

1. 阅读新稳定版的变更，在 `CHANGELOG.md` 记录所选版本和提交。
2. 检查上游是否已实现 Plus 功能，去掉重复的补丁。
3. 合并该标签，保留仍需要的增强并检查冲突、快捷键和已有配置。
4. 更新 Plus 版本和更新日志，本地编译和回归测试后供用户试用。经确认推送，再按正式构建流程用 Actions 独立验证便携 ZIP。
