# 与原版 RustyFiles 的差异说明

本仓库是基于开源项目 [rustyfiles](https://github.com/rustyfiles/rustyfiles) 的**二次修改版（fork）**，在原版基础上增加了若干自定义功能。

## 许可证与来源

- 原版采用 **MIT License**（见根目录 [`LICENSE`](./LICENSE)），原作者：Özer Güzel (gelenmedya)。
- MIT 许可允许自由修改、再分发与二次发布，仅需保留原版权与许可声明。本仓库已保留 `LICENSE`，因此**本次修改与分发符合 MIT 条款，不构成侵权**。
- 若你修改了代码，建议遵循 MIT 惯例在派生作品中保留原版权声明；本文件即作为"派生作品说明"。

## 相对原版的新增 / 增强

### 1. 横向收藏夹栏（窗口最上方）
- 在标题栏与工具栏之间新增一行**横向收藏栏**，替代原侧边栏的纵向收藏。
- 收藏显示**文件夹真实彩色图标**（读取 `desktop.ini` 自定义图标 / 系统图标缓存），不再是灰暗默认图标。
- 支持**命名分组**：组名 + 彩色圆点 + 折叠箭头；可对组**重命名、改颜色（8 色预设）、删除**。
- 外部文件夹可**拖放到组头**加入对应组，或拖到末尾 "+" 进入扁平列表。
- 收藏图标右键菜单：**收藏/取消收藏、移动到分组（可新建命名分组）**。
- 相关改动：`crates/rf-app/src/workspace.rs`（`render_fav_strip`、`fav_group_menu`、`fav_chip_menu`）、`crates/rf-app/src/image_cache.rs`（`folder_picture`）、`crates/rf-app/src/settings.rs`（`FavGroup`、`fav_groups`）。

### 2. 双窗口对比模式
- 工具栏地址栏左侧新增一个**双列图标按钮**（提示：双窗口对比，快捷键 Ctrl+Shift+D 复用原版双窗格）。
- 点击后：确保当前 tab 为左右双窗格布局，并在当前窗口**右侧**开一个新窗口，两个窗口可**互相拖放**文件/文件夹。
- 相关改动：`crates/rf-app/src/workspace.rs`（`compare_mode`、工具栏 `omni-dual` 按钮）。

### 3. 便携模式（绿色版）
- 通过环境变量 `RUSTYFILES_CONFIG_DIR` 将配置目录指向便携目录（如 `data\`），不写注册表。
- 首次启动自动在便携目录种入示例收藏（`D:\Agent`）。
- 相关改动：`crates/rf-app/src/portable_init.rs`、`crates/rf-win/src/portable.rs`、`crates/rf-app/src/settings.rs`（`seed_portable`）。
- 附带启动脚本：`rustyfiles-portable.bat`（在 `rustyfiles_protable/` 目录，未入 git）。

## 未改动部分
原版的文件管理、标签页、双窗格、搜索、压缩包、回收站、预览等核心功能保持不变。

## 构建
```bash
# 需要 Rust 工具链（stable）
cargo build --release -p rf-app
# 产物： target/release/rustyfiles.exe
```

## 与原版上游同步
本仓库为独立 fork，未保留 upstream 远程。如需合并上游更新，可：
```bash
git remote add upstream https://github.com/rustyfiles/rustyfiles.git
git fetch upstream
# 然后 rebase / merge，注意 .github/workflows 需要 workflow 权限的 token
```
