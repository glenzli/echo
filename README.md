# Echo

[Read in English](README.en.md)

Echo 是一个本地优先的声音资料库。整理本地录音、音频素材和 Wave 工程，按描述、标签或转写检索，并定位到对应片段回听。原录音、用户校准、聆听历史与可追溯的试听版本保存在本机。

![Echo 中用一句会议原话找回录音，右侧显示波形与转写](docs/screenshots/library-search.zh-CN.png)

*Echo Alpha 1 实拍，使用合成会议录音。*

## 下载

[Echo 0.1.0 Alpha 1](https://github.com/glenzli/echo/releases/tag/v0.1.0-alpha.1) 适用于搭载 Apple 芯片、运行 macOS 26 或更新版本的 Mac。打开 DMG，把 Echo 拖到「应用程序」。安装包包含 Qt 和 FFmpeg，采用临时签名，尚未获得 Apple 公证。发布页提供校验值、第三方许可和对应源码信息。

这一版加快了大资料库的搜索准备和高级筛选。使用「重温」保存播放位置后，返回搜索即可在「最近聆听」中找到对应录音。

## 整理与回听

- **记忆库与素材**可导入本机录音、文件夹和已保存的 Wave 工程。多音轨媒体可选择要收录的音轨。用声音集、标签、评分、喜欢和复合筛选整理收藏，处理版本与来源关系跟随声音保留。
- **重温**集中展示最近收录、最近聆听、未听完与往年今日。管理页可检查缺失的原始路径，片段书签也可重新定位到经内容校验的原录音。
- **聆听模式**可把当前声音集、搜索结果或多选按时间或当前顺序接续播放，并设置段间留白。按 `⌘⇧L` 打开，空格播放或暂停，左右方向键切换，Esc 退出。还可以给原录音的时间段加书签，保存成以后能续听的队列。
- **版本与来源**记录声音之间的关系、导入来源、听过的版本和用户修订。Echo 可按内容身份去重，并保留来源声明。

## 查找声音

文件名、标签、录音说明和转写都可以搜索。默认记忆库先显示本地索引命中，再补齐其他匹配与排序；集合和筛选条件会限制检索范围。会议搜索可用主题、关键词或一句记得的原话，支持部分英文拼写错误、词序变化和常见中英会议术语。转写匹配可查看摘录并回听相应的原录音时间点。

- **Infer Runtime** 提供可选的本机转写、时间对齐、声音描述和索引能力，具体能力取决于已配置的本机模型。启用搜索助手后，Echo 可在结果证据较弱时换词并在本机核对片段。可在结果里校准标题、标签或文字。
- **云端扩词**需要逐次确认，并走 Infer Runtime 已授权的搜索路由。请求只携带这次确认的搜索词。返回的扩词在本机库里继续检索。
- **Codex 侧栏**需要本机已登录的 Codex 和一次显式启用。可让 Codex 帮你找录音、排聆听顺序或准备声音集，涉及应用方案时由你确认。Codex 收到你主动发送的指令和匿名工具回执；录音、转写、录音名称与文件路径留在 Echo。

## 与 Wave 协作

在记忆库或素材中选中声音，点击编辑即可交给本机的 Wave。多选声音可以按顺序或分层交给 Wave 编排。Echo 会保留原始录音，并用所选内容准备独立工程。**设置 → Wave** 默认自动发现安装，也可以指定应用或可执行文件。[Wave](https://github.com/glenzli/wave)

编辑后可以导入音频成品，也可以收录保存好的 `.wave` 工程。自动生成试听音频需要支持后台试听渲染接口的 Wave 开发构建；公开 Alpha 1 尚不提供该接口，可直接从 Wave 导出音频后在 Echo 收录。Wave 在后台生成试听音频时，Echo 整理等待状态、试听历史和默认版本。新版渲染完成前，有试听旧版的声音可以继续回听。可在声音的「聆听版本」中选默认版、重试渲染或把当前版本固化为音频，也可以在「关联声音」中查看来源和返回版本的关系。旧 `.echo` 工程可由 Wave 打开并另存为 `.wave`。

## 从源码运行

Echo 使用 Qt、Rust 和 C++ 的桌面技术栈。以下是已验证的 macOS 构建方式，验收环境为 Apple Silicon、macOS 27.0.1 和 Qt 6.11.2。通用构建依赖包括 CMake 3.28 或更新版本、Ninja、Python 3、`pkg-config`、FFmpeg 开发库、Rustup，以及包含 Quick、Multimedia、Concurrent 和 LinguistTools 的 Qt 6.11；macOS 还需要 Xcode 命令行工具。Rust 版本由仓库的 `rust-toolchain.toml` 固定。若 CMake 找不到 Qt，可用 `CMAKE_PREFIX_PATH` 指定 Qt 安装目录。

```sh
git clone https://github.com/glenzli/echo.git
cd echo
./scripts/build_and_promote_debug.sh
./scripts/run_debug.sh
```

首次启动会打开本地开发库。可给启动脚本传入独立的 Catalog 和缓存目录，便于单独试用。导入、波形、浏览、播放以及已有索引的搜索可在未配置 Infer Runtime 时使用。需要新转写或描述时，在 **设置 → Infer Runtime** 中配置对应能力。本仓库保留源码开发流程，开发预览期间建议为重要录音保留备份。[桌面构建与验证](apps/desktop/README.md) · [Infer Runtime](https://github.com/glenzli/infer-runtime)

## 项目资料

- [产品设计与里程碑](ROADMAP.md)
- [桌面应用与兼容引擎](apps/desktop/README.md)
- [CLI 检查、导入与无界面编辑](apps/echo-cli/README.md)
- [Rust／C++ 音频桥](crates/echo-bridge/README.md) · [桌面服务边界](crates/echo-desktop-bridge/README.md)
- [第三方来源与许可](THIRD_PARTY_NOTICES.md)

Echo 使用 MIT 许可。[许可证](LICENSE)
