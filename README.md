# Echo

[中文](#中文) · [English](#english)

---

<a id="中文"></a>

## 中文

> **开发预览。** Echo 仍在快速迭代，功能、交互和持久化格式都可能调整。建议使用独立测试声音库体验，并为重要录音保留备份。

Echo 是一款 local-first 的声音记忆与收藏库。记忆库保存想留下的原录音、处理版本和声音作品；素材提供配乐、环境声与音效。独立的 [Wave](https://github.com/glenzli/wave) 负责精细剪辑与编排，[Vox](https://github.com/glenzli/vox) 负责配音制作。

Echo 与 [Shadow](../shadow) 属于同一系列：Shadow 面向照片与 RAW，Echo 面向声音与录音。长期方向是在用户控制下，把原始录音、可追溯的机器理解、聆听历史和用户校准组织成声音记忆。当前开发版提供记忆库、素材、渐进式本地理解和 Wave 聆听版本。

### 与 Wave 协作

- 在记忆库、素材库选中录音后，点击在 Wave 中编辑。Echo 复制所选声音及其已保存的处理版本和来源声明，生成独立工程；原音频和收藏库保留。
- 多选原始录音可以按顺序或分层交给 Wave 编排。旧 `.echo` 工程可由 Wave 打开并另存为 `.wave`。
- 用「导入…」收录录音、导出音频或已保存的 `.wave`，可以混合选择。Echo 在后台准备工程的试听。有关联的声音在新版生成期间可以继续播放上一版。声音详情的「聆听版本」提供固化成音频、更新、重试和设为默认。
- 导入时可关联库内声音或历史编辑副本，在「关联声音」中双向查看。Echo 按内容身份去重，保留来源声明，并为新音频排队生成波形和识别。
- 「设置 → Wave」默认自动发现本机安装，也可指定 `.app` 或可执行文件，并查看编辑和后台渲染状态。

### 聆听模式

在记忆库工具栏点击播放图标，或按 `⌘⇧L`，可把当前声音集、搜索结果或多选固定成一轮。选择从近到远、从远到近或当前顺序，再设置段间留白。空格开始、暂停或继续，左右方向键切换声音，Esc 退出。录制时间缺失时使用入库时间。

遇到打不开的录音时，聆听会继续播放后面的声音，并显示跳过数量。耳机等输出设备切换时，播放会停在当前进度，设备就绪后按空格继续。

### 设计方向

- **先聆听，后编辑**：Audio Space 以声音墙、声音集和重温为入口；时间轴不是应用的默认首页。
- **Original 保持不变**：调整以版本保存，缓存可以重建，导出记录所使用的来源与处理版本。
- **Analysis 不是事实**：文字、事件、情绪、地点和语义近邻都保留模型与执行来源；用户校准独立于模型证据。
- **本地智能**：后台理解通过本地 Infer Runtime 执行，不进入实时音频回调，也不阻断资料库浏览和播放。
- **创作边界明确**：Creative VFX 只处理用户显式选择的既有录音，默认可旁路且不覆盖 Original；生成补充采用显式采纳、来源披露和重温筛选的方向，当前支持短旁白候选生成、分别试听和显式采纳，生成身份保留。
- **编排保持可追溯**：每个片段标明记忆或素材用途，并固定 Original 与处理版本；项目内精细编辑只更新该片段。收进记忆库时固定一个已完成的混音版本，后续项目编辑不会自动替换它。

### 当前可体验与旧工程兼容

- **独立编辑**：`./scripts/run_debug.sh --edit` 调用本机 Wave。Echo 保存声音、来源和用于回听的版本。

- **记忆库与重温**：导入本地文件夹，通过声音墙、声音带、单音详情、搜索、复合筛选、Like、评分和声音集整理录音；磁带可切换记忆、素材或原录音，将当前结果虚拟首尾相接以连续试听，不生成新的拼接文件；继续聆听、往年今日、最近聆听和新内容由可追溯的本地状态生成。
- **来源标记**：可给原始时间选区或整份来源声明 AI 处理、生成补充或对白重建，并保留修改历史。标记随工程和可听的编排引用传递；磁带默认排除已标记的生成来源，也可显式包含。未标记不代表已验证实录。
- **素材**：编辑器内提供本项目、记忆库和素材入口，可搜索、独立试听并加入轨道。导入文件保存为 Catalog 旁的持久副本，可只归项目或保留为全局素材；独立素材页提供类别与已有 AI 声音事件筛选。
- **声音理解**：导入后在后台渐进提取文字、时间对齐、声音事件与情境信息，并允许用户校准展示结果；精确文字检索、基于证据的自然语言检索，以及面向短、无文字录音的有限 CLAP 检索彼此保留独立证据空间。
- **找回会议与原话**：搜索会议主题、几个记得的词或一句原话，结果显示匹配来源和文字摘录。支持词序变化、部分英文拼写错误和常见中英会议术语。选中转写命中后可从时间点试听原录音。搜索框旁可逐次确认云端扩词，经 Infer Runtime 授权后仅提交本次查询。
- **本机搜索助手**：从搜索框旁打开右侧栏并启用。原搜索结果先呈现，证据弱时助手会换词并核对片段。侧栏显示搜索进度、可回听的原话，也可补充线索。录音和转写留在本机，云端扩词可另行确认。
- **非破坏性调整**：独立的声音调整工作区提供裁剪、淡入淡出、增益、EQ、Dynamics、响度测量、录制缺陷修复、空间处理、效果顺序与局部作用范围，并支持 Original／Adjusted A/B、撤销重做和显式保存版本。
- **确定性 Creative VFX**：Scene、Delay、Modulation、Tape、Pitch、Freeze、Granular 等处理与恢复性调整分域，可独立启用、旁路和保存，不把生成内容伪装成原录音。
- **编辑中的 AI**：显式转写最多五分钟的原始音频选区，按句段或可用的对齐词段定位、试听、隐藏或仅保留音频，保留边界余量与撤销。可复制完整或勾选的转写，或导出 TXT、SRT、WebVTT；字幕使用原录音时间，没有时间信息时仍可导出文字。独立模式只把结果保存在当前工程。素材搜索先显示字面结果，再补充已有索引的语义候选。
- **声音编排**：可从资料库多选按顺序或分层创建独立编排，在最多 8 条轨道、256 个片段和 4 小时范围内移动、跨轨、分割、裁剪、复制、淡化、叠加和混合；轨道提供增益、声像、Mute／Solo，Master 提供增益与 limiter，并支持撤销重做、保存不可变版本、试听和多格式混音导出。片段音量包络可编辑和旁路，也可根据参考轨峰值活动生成配乐闪避曲线；来源处理可复用，并提供所选片段范围的循环试听。来源准备后，混音按块生成进入短缓冲，无需等待整段混音文件；增益、声像和 Mute／Solo 等混音控制可在试听中生效；音频结构或效果链变化需要重新准备。
- **方案与交付**：可保存和应用处理方案，以 WAV、FLAC、MP3 或 M4A 导出单条录音或有界批次；导出与频谱修复工作副本保留来源版本和处理记录。
- **精确定位**：单音时间轴可输入秒数或时分秒，建立毫秒级选区；多轨可直接跳到指定时间。选择范围只调整视图，不改音频。
- **批量编排**：Cmd／Ctrl／Shift 点选片段，整体移动、跨轨、复制、分割或删除；波纹删除可作用于所选轨道或全部轨道，保留跨越删除区间的声音首尾。Alt 拖动只滑移片段内部的来源，批量操作可以一步撤销。

### 当前边界

- Echo 目前是面向 macOS Apple Silicon 的开发预览；Catalog、调整图和交互格式仍可能变化。
- 本地智能能力需要已配置且具备相应能力的 Infer Runtime。Runtime 不可用时，导入、浏览、波形、播放和既有 DSP 调整仍可使用。
- 人物、地点、情绪和声音类型目前主要是可追溯的模型证据或提示，不代表完整的人物关系、地理关系或事实确认系统。
- CLAP 原声音检索当前只覆盖有界的短录音切片；长录音的完整分段语义检索仍在建设中。
- 神经降噪、源分离、环境声生成与音频延长尚未完成；短旁白生成已提供显式候选流程。公共仓库也不分发模型文件。来源标记来自用户声明或音频文件携带的声明，编排按整份来源保守披露。WAV／FLAC 导出嵌入精简来源类别，重新导入会恢复标记；声明未经认证，外部转换可能移除元数据。私人说明和路径仍留在 Echo。
- 已保存混音可从记忆库重新打开来源项目；当前不将一个混音项目嵌套为另一个项目的片段。项目内精细编辑使用原始频谱修复，渲染后工作副本仍属于单音处理入口。
- 声音编排不是通用 DAW：当前不提供录音、输入监听、MIDI、速度网格、时间拉伸、插件宿主、发送总线、任意路由、轨道参数自动化或视频同步。

### 自动化检查

`echo-cli probe <音频文件> --json` 输出一个版本化 JSON 对象，包含 `has_audio`、编码/容器、`sample_rate_hz`、`channels` 和 `duration_ms`；默认仍为人类可读文本。此检查不打开 Catalog、不启动推理，也不输出原始自由文本元数据。`echo-cli import` 保存绝对来源路径，方便从另一工作目录继续使用。`echo-cli edit run` 通过同一处理服务提供首阶段无 GUI 编辑：增益、裁剪、线性淡入淡出、持久会话重开及 WAV 导出；复杂效果渲染、多轨和批量仍未暴露。`echo-cli capabilities` 返回明确的覆盖与 Infer 状态；详见 [CLI 覆盖矩阵与协议](apps/echo-cli/README.md)。

### 运行开发版

已有准备好的本地开发环境时，可启动当前 canonical debug：

```sh
./scripts/run_debug.sh
```

构建、验证与 Debug 提升流程见[桌面应用开发说明](apps/desktop/README.md)。

### 项目导航

- [产品设计与里程碑](ROADMAP.md)
- [桌面应用与交互边界](apps/desktop/README.md)
- [CLI 覆盖矩阵与无 GUI 编辑](apps/echo-cli/README.md)
- [Rust／C++ 音频桥](crates/echo-bridge/README.md)
- [桌面服务边界](crates/echo-desktop-bridge/README.md)
- [第三方来源与许可](THIRD_PARTY_NOTICES.md)

---

<a id="english"></a>

## English

> **Development preview.** Echo is evolving quickly, and features, interactions, and persistent formats may change. Use a separate test Library and keep backups of important recordings.

Echo is a local-first sound-memory library. It collects original recordings, adjusted versions and sound works; materials supply music, ambience and effects. [Wave](https://github.com/glenzli/wave) is the independent audio editor, and [Vox](https://github.com/glenzli/vox) produces voice recordings.

Echo is the audio sibling of [Shadow](../shadow): Shadow works with photographs and RAW files, while Echo works with sound and recordings. The long-term direction is to organize immutable recordings, traceable machine understanding, listening history, and user calibration into a sound-memory system under the user's control. The current build provides a memory library, global and project materials, progressive local understanding, non-destructive processing, and multitrack arrangement.

### Working with Wave

- Select a recording in the memory or materials library and choose Edit selected sound in Wave. Echo creates a private project with the selected source, saved processing revision and source disclosure; the existing recordings and collection are preserved.
- Arrange multiple selected originals in sequence or layers in Wave. Wave can open old `.echo` projects and save them as `.wave`.
- Use **Import…** to add recordings, finished exports, and saved `.wave` files together. Wave prepares project audio in the background. Echo retains completed editions and keeps the previous edition available while rendering. Open **Listening versions** from the sound to finish it as audio, update or retry a render, or select the default edition.
- Optional import links connect an existing sound or its earlier editing copy. Open **Related sounds** to inspect or unlink either side. Echo deduplicates by content, retains embedded source disclosures, and queues waveform preparation and recognition for new audio.
- **Settings → Wave** discovers the local app by default. Choose a specific application or executable to check its editing and background rendering capabilities.

### Listening mode

Use the play icon in the memory library toolbar or press `⌘⇧L` to capture the current collection, search results, or multi-selection. Choose newest first, oldest first, or the current order and set the pause between sounds. Press Space to play or pause, Left or Right to change sounds, and Esc to close. The sort uses the date added when the recording date is unavailable.

Listening continues past unreadable recordings and displays how many were skipped. When the audio output changes, press Space to resume from the held position once your device is ready.

### Design direction

- **Listen first, edit second**: Audio Space starts with the Sound Wall, collections, and Revisit. A timeline is not the application's home screen.
- **Keep the Original unchanged**: adjustments are saved as revisions, caches are rebuildable, and exports record the source and processing revision they used.
- **Analysis is not fact**: text, events, emotion, location, and semantic neighbors retain model and execution provenance. User calibration remains separate from model evidence.
- **Local intelligence**: background understanding runs through the local Infer Runtime, stays outside the real-time audio callback, and never blocks Library browsing or playback.
- **Explicit creative boundary**: Creative VFX process only recordings the user selected, remain bypassable, and never overwrite the Original. Generated additions require explicit acceptance, source disclosure, and revisit controls. Short narration candidates can be generated, auditioned separately, and explicitly accepted with their generation identity retained.
- **Traceable assembly**: each clip identifies its memory or material role and pins an Original and processing revision. Precision editing inside a project changes only that clip. Keeping a mix in memory pins a completed listening edition; subsequent project edits do not replace it.

### Available in the current build and legacy compatibility

- **Independent editing**: `./scripts/run_debug.sh --edit` launches the local Wave app. Echo keeps the sounds, source relationships and listening editions.

- **Memory library and Revisit**: import local folders and organize recordings through the Sound Wall, Sound Tape, single-sound detail, search, compound filters, Likes, ratings, and sound collections. Sound Tape switches between memories, materials, and originals and virtually joins the results for continuous listening without creating a concatenated file. Continue Listening, On This Day, Recently Played, and new additions are derived from traceable local state.
- **Source labels**: Declare AI processing, generated additions, or reconstructed speech for Original-time intervals or entire sources, with correction history. Labels travel with projects and audible arrangement references. Tape excludes declared generated sources by default and offers explicit inclusion. Unmarked sources are not verified recordings.
- **Materials**: the editor contains Project, Memories, and Materials bins with search, independent audition, and track placement. Imported files are durable copies beside the Catalog and can stay project-only or enter global materials. A separate material page filters by user category and existing AI sound events.
- **Sound understanding**: progressively extract text, alignment, sound events, and contextual information in the background, with user calibration over the displayed result. Exact text retrieval, evidence-based natural-language retrieval, and limited CLAP retrieval for short recordings without text remain separate evidence spaces.
- **Meeting recall**: search by topic, remembered keywords, or a quote. Results show the evidence and matched excerpt. Search handles reordered terms, common Chinese and English meeting vocabulary, and some English typos. Select a transcript match to audition its time in the original recording. With an authorized Infer Runtime route, you can send the current query for cloud expansion after confirming it.
- **On-device search assistant**: enable it in the right sidebar beside the search field. Initial results appear first. For weak matches, the assistant tries additional terms and checks transcript passages. Review its progress, audition a verified quote, or add a clue. Recordings and transcripts stay on the device. Cloud keyword expansion has its own confirmation.
- **Codex Library collaboration**: open **Codex** in the search sidebar and enable chat to use the signed-in local Codex CLI. Search the active collection and filters, follow up in the same conversation, audition matches locally, and review proposed listening sequences or new collections. Codex receives submitted instructions and anonymous tool receipts. Titles, recording paths, transcripts, audio and precise audition times stay in Echo. **Connect external Codex** exposes the same tools to a new local Codex session until the window disconnects.
- **Non-destructive adjustment**: a dedicated workspace provides trim, fades, gain, EQ, dynamics, loudness measurement, recording repair, space processing, effect ordering, and bounded effect regions, with Original/Adjusted A/B, undo/redo, and explicit version saving.
- **Deterministic Creative VFX**: Scene, Delay, Modulation, Tape, Pitch, Freeze, Granular, and related processing remain separate from restoration. Each can be enabled, bypassed, and saved without presenting generated material as the original recording.
- **Editor AI**: explicitly transcribe up to five minutes of original audio, then locate, audition, hide or keep a segment or available aligned unit with boundary padding and undo. Copy the complete or selected transcript, or export TXT, SRT, or WebVTT; subtitles use original-recording times, and untimed results remain available as text. Independent mode keeps evidence in the current project. Material search shows literal matches first, followed by semantic candidates from existing indexes.
- **Sound Assembly**: create a sequence or layered assembly from a Library selection, then move, re-track, split, trim, duplicate, fade, overlap, and mix up to 256 clips across 8 tracks and 4 hours. Track gain, pan, mute/solo, master gain and limiting, undo/redo, immutable version saves, preview, and multiformat mixdown are included. Once sources are prepared, preview mixes into a short streaming buffer without rendering a complete mix file; gain, pan, and mute/solo controls can update during audition; audio topology or effect-chain changes require preparation again.
- **Recipes and delivery**: save and apply processing recipes, then export one recording or a bounded batch as WAV, FLAC, MP3, or M4A. Exports and rendered spectral-repair working copies retain their source revision and processing record.
- **Exact navigation**: enter seconds or a timecode for a millisecond source selection, or jump to a project time in the arrangement. Selecting a range changes the view without editing the audio.
- **Batch arrangement**: Cmd/Ctrl/Shift-click clips to move, re-track, duplicate, split, or delete them together. Ripple deletion affects selected tracks or all tracks while preserving the tails of crossing clips. Alt-drag slips source audio inside fixed clip boundaries; each batch edit takes one undo step.

### Current boundaries

- Echo is currently a development preview for macOS on Apple Silicon. Catalog, adjustment-graph, and interaction formats may continue to change.
- Local intelligent features require a configured Infer Runtime with the relevant capabilities. Import, browsing, waveforms, playback, and existing DSP adjustments remain usable when the Runtime is unavailable.
- People, place, emotion, and sound-type projections are currently traceable model evidence or hints, not a complete identity, relationship, or fact-confirmation system.
- Raw-audio CLAP retrieval currently covers a bounded short-recording slice. Complete segment-level semantic retrieval for long recordings is still under development.
- Neural denoise, source separation, ambience generation, and audio extension remain unavailable; short narration generation has an explicit candidate workflow. The public repository does not distribute model files. Source labels come from user declarations or imported file declarations and propagate conservatively for whole referenced sources. Exports embed a compact source-kind declaration in WAV/FLAC metadata, and Echo restores it on import. These are unauthenticated declarations; external conversion may strip them. Private notes and paths remain in Echo.
- Saved mixes reopen their source project; nesting a mix project inside another project is not supported. Project clip editing supports original spectral repair; post-render working copies remain in the single-sound workspace.
- Sound Assembly is not a general-purpose DAW. Recording, input monitoring, MIDI, tempo grids, time stretching, plug-in hosting, sends, arbitrary routing, track-parameter automation, and video sync are outside the current module.

### Automation inspection

`echo-cli probe <audio-file> --json` emits one versioned JSON object with `has_audio`, codec/container, `sample_rate_hz`, `channels`, and `duration_ms`. Human-readable text remains the default. Inspection opens no Catalog, starts no inference, and excludes raw free-text metadata. `echo-cli import` retains absolute source paths so another working directory can continue using them. The CLI does not yet expose DSP editing or audio export; those remain desktop service capabilities.

### Run the development build

With an existing local development setup, launch the current canonical debug build:

```sh
./scripts/run_debug.sh
```

See the [desktop application guide](apps/desktop/README.md) for build, validation, and Debug promotion details.

### Project navigation

- [Product design and milestones](ROADMAP.md)
- [Desktop application and interaction boundaries](apps/desktop/README.md)
- [Rust/C++ audio bridge](crates/echo-bridge/README.md)
- [Desktop service boundary](crates/echo-desktop-bridge/README.md)
- [Third-party provenance and licenses](THIRD_PARTY_NOTICES.md)

## License

Echo is free software under the MIT License. See [LICENSE](LICENSE).
