# HDR Image Viewer Plus 维护规范

## 项目范围

- 程序显示名为 HDR Image Viewer+。目标为 Windows 11 x64，发行形式为绿色便携 ZIP。
- 以原作者 [`linyusenzz/HDRImageViewer`](https://github.com/linyusenzz/HDRImageViewer) 的 Rust 正式发布为基线。首版 Plus 2.0.1 对应上游 `v2.0.5`（`bc0e842fb9de18a57d38ba06e21c356435574c90`）。
- 工作区根目录就是 Git 根目录。Rust 工程在 `rust/`。保留构建必需的共享资源、原生 OpenEXR 桥接、编解码流程、上游署名和许可证。
- 保留独立的程序身份和 Plus 版本号。除以下三项增强外，界面、HDR 渲染、编解码、功能和快捷键均跟随上游。保留快捷键自定义、F11 全屏和 Alt+Enter 文件详情，不添加 Enter 全屏。

## Plus 模块与上游边界

- **双击缩放**　`rust/src/plus/double_click.rs` 通过 `viewer/zoom.rs` 的 `#[path]` 引入，复用原版私有动画引擎。仅鼠标左键双击围绕指针切换至 100% 并恢复原比例和位置。支持单图、双图和系统动画开关，关闭增强后恢复双击适应窗口。保留原版触摸和手势。对比模式仅接入双图倍率、平移及动画所需接口。
- **详情分组记忆**　`rust/src/plus/inspector.rs` 将原版分组状态映射到 `inspector_sections`。默认只展开「文件」和「EXIF」。翻图和重启均保留用户选择，保持已保存的位序兼容。原版 `viewer/inspector.rs` 负责界面。
- **便携配置**　`rust/src/plus/portable.rs` 以 EXE 所在目录为准，设置存入 `config/viewer.ini`，照片整理记录存入 `config/library-v1/`。不依赖启动工作目录，不自动迁移旧配置，不回退到 AppData。保留上游 `HDR_VIEWER_SETTINGS_DIR` 用于隔离测试。更新程序时保留用户的 `config`，不得将个人数据提交或打包。
- `rust/src/plus/mod.rs` 统一读写增强选项，继续使用上游配置写入机制。新增逻辑优先放在 Plus 模块内。上游文件只保留必要的调用、状态、设置入口和资源接入。每项增强独立提交，避免复制原版实现。
- 已撤回 WARP 缓存预览修正。保持上游 `rust/src/renderer/fit.rs`、`rust/shaders/Fit.hlsl` 和 `Fit.PS.cso` 一致。软件渲染下可能出现临时预览局部透明或原版测试失败。遇到上游问题先报告并区分运行时代码及测试环境，未经确认不修改渲染算法、着色器或放宽测试。

## Git 与文件

- GitHub 使用关联上游的 Fork，`origin` 指向 `demonqiqi/HDRImageViewerPlus`，`upstream` 指向原作者。`plus` 是唯一的日常开发分支及默认分支。
- 编写代码、调试、测试和 Git 提交均在本地完成。个人增强按功能独立提交。GitHub 用于远程备份、获取上游更新和正式构建。默认只同步明确选择的 Rust 稳定标签，避免自动同步分支最新提交。
- 每次远程推送、删除仓库和发布 Release 前都需要用户确认。日常沟通使用简体中文。
- 源码与维护文件保存在项目根目录和原有子目录内。避免引入旧 C# 工程、Plus 1.0 代码、重复源码、备份及历史版本目录。
- 便携 ZIP 放在 `artifacts/`。产物、缓存、临时文件和日志不进入 Git。用完清理临时工作文件。新增辅助 CMD、BAT 或 PowerShell 脚本前先说明用途。

## 构建与验证

- **当前暂停编译，待用户确认。** 在用户确认恢复前，只做源码审查、格式和差异检查，不执行 Cargo 检查、编译、测试、着色器生成、打包或触发 Actions。确认恢复后移除此暂停说明。
- 本地使用 Windows x64、Rust stable MSVC、Visual Studio Build Tools 和 Windows SDK。从仓库根目录运行 `cargo build --locked --manifest-path rust/Cargo.toml`。先跑针对改动的测试，再执行 `cargo test --locked --release --manifest-path rust/Cargo.toml`。测试进程的 `HDR_VIEWER_SETTINGS_DIR` 指向 `rust/target/plus-test-settings`，保护日常配置。
- 本地可复用同一上游正式版的 x64 编解码库，核对发布包 SHA-256 和 `eng/codecs.lock.json`。开发依赖放入忽略的 `external/encoders/x64` 和 `native/HdrImageViewer.Native/build/x64/Release`。修改 HLSL 时按 `rust/build.ps1` 的参数同步更新对应的内嵌 CSO，避免重编无关着色器。
- 日常推送不自动运行 Actions。正式构建时在已确认推送的 `plus` 提交上手动触发 GitHub Actions，独立运行完整默认测试、编译和打包。复用 `.github/actions/build-codecs` 和 `rust/package-preview.ps1 -Release`。
- 沿用 `rust/Cargo.lock`、`eng/codecs.lock.json`、上游的原生库与 ZIP 完整性校验。ZIP 的版本来自 Cargo，须与 PE 版本一致。
- 实际启动查看器、交互操作和 HDR 视觉验收由用户执行。自动化测试结果与用户验收分开记录。
- Actions 产物用于测试和下载。创建 GitHub Release 需要用户单独确认。

## 更新上游

1. 阅读新稳定版的变更，核对正式标签和提交，在本文件记录基线。`CHANGELOG.md` 的版本标题注明上游标签，正文只写三项 Plus 增强的用户可见变更。省略上游已有功能、程序身份、构建流程和内部维护记录。
2. 检查上游是否已实现 Plus 功能，去掉重复的补丁。
3. 合并该标签，保留仍需要的增强并检查冲突、快捷键和已有配置。
4. 更新 Plus 版本和更新日志，本地编译和回归测试后供用户试用。经确认推送，再按正式构建流程用 Actions 独立验证便携 ZIP。
