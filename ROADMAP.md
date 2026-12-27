# Echo ROADMAP

本文档是 Echo 的产品设计与工程决策记录。改动架构、数据模型或里程碑边界时，先更新这里。

## 片段书签与聆听队列

- 资料库的原话卡和声音详情可以保存片段书签。用户确认名称与原件的起止时间，Echo 本地记录原录音身份和内容指纹。Wave 的试听版本、默认版本与声音处理不会改写片段所指的源时间轴。
- 同一书签可以加入多个具名聆听队列，队列保存人工顺序。回听固定一轮队列并准确播放每段的范围，沿用聆听模式的段间留白、导航与输出中断恢复规则。片段播放不改变整条声音的继续聆听位置。
- 具名队列按书签身份保存续听位置。暂停、播放被接管、关闭界面或正常退出时保存已听到的源时间，播放期间定时保存。下次可继续或从头听。调序保留书签断点，移除断点书签时清除断点，完整播完也清除断点。续听片段不可用时，从队列里下一段可用的书签继续，并在界面提示。
- 进入回听时在后台校验原件，同一轮每个原件只校验一次。源文件缺失、内容变化或已移出资料库时，书签与队列仍可查看，回听会跳过不可用的片段。手动重新定位只接受内容相同的文件，重新导入相同原件后也可恢复回听。删除书签会从队列中移除该书签，删除队列保留其中的书签。

## 2026-12-27：统一声音导入与偏好

- 导入入口识别音频和 `.wave`。已登记声音的来源、试听版本和固化操作跟随声音详情。Wave 工程继续由 Wave 打开和渲染，结果进入相同的记忆库或素材库。
- 设置保存外观、语言、默认聆听顺序与间隔、启动扫描偏好和本机 Wave 路径。默认自动发现 Wave，设置中的检查与实际编辑、渲染使用同一套能力检测。

## 2026-12-27：Wave 工程聆听版本

- Echo 的编辑入口启动本机 Wave，并为选中的库内声音准备 `.wave` 副本。旧 Echo 工程入口退出库界面。源文件和已有声音身份继续保留。
- 回库可将导出固化为可播放音频，也可登记已保存的 Wave 工程。登记工程时 Echo 固定本次输入文件字节并请求独立 Wave 进程渲染。Wave 使用正常混音链处理私有工程副本；Echo 校验并收录完成的音频，在库里记录等待、失败、历史版本与当前试听。新版就绪前继续使用上一个已选版本。工程保存本身无需渲染。

## 2026-12-27：持续聆听与编辑副本恢复

- Echo 为已准备并验证的 Wave 编辑副本保存库内记录，固定来源版本，供下次收录时明确选择。可在回库窗口重新打开仍可用的副本；即使副本已被移走，也能用留下的来源版本建立用户关联。关联记录仍以实际入库的音频字节为准，Wave 的便携工程格式沿用现有兼容合同。
- 一轮聆听遇到无法打开或解码失败的声音会继续前进，并显示跳过数量。库视图遇到波形生成失败时继续呈现条目。音频输出故障停在原位置等待用户，播放设备可用后从该位置继续。手动停止或其他播放替换仍会解除自动推进。设备回调只读预备音频，判断和恢复在主线程完成。

## 2026-12-26：声音库回库与聆听

- 日常闭环由 Echo 的识别、检索、收藏和回听组成。Wave 独立编辑，导出的音频由用户明确收录为记忆或素材。回库可以关联当前明确选择的已保存来源版本，支持原录音、调整版和已保留的编排版本；关系标为用户确认。实际导出字节按内容去重，沿用识别队列。用户关联和入库在同一事务登记，库内可双向查看。便携工程的 Catalog 格式仍由现有 Wave 兼容边界决定。
- 聆听模式固定当前声音结果或多选形成一轮队列。按录制时间回溯或正序播放，缺少录制时间时以入库时间排序，也可以沿用当前结果顺序。支持可选的段间留白，正常播完才推进；暂停、跳段、退出均可用键盘。生成来源需明确纳入，原始磁带沿用其原件筛选。队列播放使用已保存的声音、应用现有聆听进度规则，回库、索引刷新或其他浏览操作不会重排正在播放的一轮。

## 2026-12-23：独立 Wave 编辑器

- Echo 的日常工作台聚焦声音收藏、检索、重温和复用素材。
- 编辑和编排移至独立 [Wave](https://github.com/glenzli/wave)，配音由 Vox 提供。三个工具通过本地、显式文件交接协作。
- 从 Echo 已保存的来源版本生成 Wave 私有工程副本，包含音频、处理、来源声明和所需依赖。已保留的混音保持固定的来源版本，原始声音库不迁移。
- 编辑结果以显式导出、记忆库或素材库收录形成新的可收藏声音；已有相同内容保留身份。旧 `.echo` 工程和历史编辑入口保留恢复能力，Wave 使用 `.wave` 独立格式。

以下是原有的架构与历史里程碑，精细声音处理与编排能力现由 Wave 发展。

## 1. 产品定义

> Echo 是一个 local-first、非破坏性的声音记忆与编辑系统。记忆库保存用户希望留下的原录音、调整版本与多轨作品；编辑器可以引用这些记忆，并从全局或项目素材中加入配乐、环境声和音效。每个结果保留清楚、版本固定的来源关系。

记忆库是日常收藏、搜索和重温的入口；完整多轨编辑与精细声音处理服务于这些内容。素材是否进入记忆库由用户决定，外部声音不再被强制当作值得长期重温的记忆。录音、MIDI 与插件宿主仍保持独立里程碑。生成式补充允许沿显式、克制、可追溯的路径进入工程与记忆；生成入口须与来源标记和重温筛选一起交付。

能力划分为六个域：

```text
Preserve   原始记录、provenance、非破坏性版本
Understand ASR、人物、情绪、声音事件、语义索引
Restore    降噪、响度、EQ、去混响、修复录制缺陷
Revisit    记忆库 / 声音集 / 记忆、素材与原始磁带
Creative   对所选真实录音做显式、可旁路的确定性场景与角色化处理
Assemble   引用记忆和素材，形成非破坏性、可追溯的声音编排与交付
```

关键定位：**记忆表达保留意图，素材表达制作用途；同一来源可以同时具有两种身份。**

系列定位：Shadow = Photo Library + RAW Developer + AI Understanding；Echo = Audio Library + Audio Restoration + AI Understanding。

## 2. 核心原则（不可动摇）

1. **Original immutable**：原始文件永不修改，永远保留 original_ref。
2. **Analysis 不是事实**：所有 AI 结果必须存 `value + model + model_version + confidence + timestamp`，模型升级后可重新分析。
3. **Cache 可全部删除**：waveform、embedding、transcript cache、render proxy 全部可重建。
4. **实时音频路径保持极度简单**：audio callback 里绝不出现 Rust→AI→Python→allocator→async 链。AI 只在后台工作，绝不侵入播放链路。
5. **记忆库是首屏**：Listen first, Edit second。第一屏不是 Timeline Editor。
6. **调整克制**：恢复性调整（Loudness/EQ/降噪/去混响/Dynamics/Trim/Fade/Channel）与
   Creative VFX 必须在产品语言、持久化身份和执行 owner 上分域。Creative 只处理用户显式选择的
   既有录音，默认关闭、可旁路、静音不生声、不改词、不克隆具体人物、不覆盖 Original，也不冒充
   Restoration。生成补充属于独立来源职责：用户主动指定用途／范围，试听候选后显式采纳；
   环境声补齐、短缺口补全和延长可以逐步接入，所有新生成内容必须显著标记。对白重建单独
   标记，不能成为原录音转写或现场事件证据。AI 降噪、源分离和生成执行分别验证 Infer 的真实合同。
7. **编排独立**：单资产 `AdjustmentGraph` 始终只拥有 Original／源时间调整；跨资产轨道、
   Clip 放置、混合时间、编排版本和 Mixdown provenance 由独立 `SoundAssembly` owner 负责。
   Clip 引用已登记声音来源及一个明确调整 revision；播放与导出先把该 revision 确定性准备为
   线性声音来源，再在编排时间混合。外部文件可以作为素材登记；编排结果可以作为记忆保存，
   但始终保留 assembly revision 与各个原始来源，不伪装成现场 Original。

### 2026-09-22：克制的生成补充与来源披露

记忆／素材表示保存和使用意图，AI 处理／生成补充／重构对白表示来源性质。不可变文件引用
只证明字节身份，不证明声音来自现场。生成补充不覆盖 Original，不自动采纳或替换已保留版本；
已采纳结果是受管持久素材，不能当作重新推理即可恢复的临时缓存。生成过程的实际输入、模型与
结果身份需由后续执行器写入，用户手动说明不冒充模型执行证据。

首批落地用户声明的来源区间：可给已导入声音的完整时长或原始时间选区标注 AI 处理、AI 生成
补充、重构对白及说明。Catalog 追加带内容 hash 的披露修订，带预期版本校验；清除标记保留历史。
旧库没有标记表示未声明，不能据此声称已验证实录。工程副本携带同一台账。素材／记忆身份不变。

当前标记保守地描述“来源含 AI”：编排引用的非静音来源传递其披露，避免在效果尾音或局部裁切
后轻率断言已消除生成成分；来源区间不冒充最终混音中精确的声学影响范围。已保存编排按固定
revision 的引用判定，当前草稿不能改写旧版本；导出保存当次来源声明快照。细粒度影响映射与
历史聆听版本选择属于后续独立切片。

磁带提供“包含 AI 生成来源”，默认关闭；原始磁带始终排除已声明的生成来源。关闭时按完整
声音条目筛选并显示排除数量，不临时静音、重混或悄悄替换聆听版本。AI 处理与生成分别呈现，
确定性 EQ／剪辑／去爆音不被归为生成。来源标记须在卡片、磁带和编辑器可见；自动分析描述
生成音频时不得提升为现场发生的事实。本批不新增模型或生成执行入口。

### 2026-09-22：音频文件携带来源声明

单音、修音工作副本、多轨 WAV 与批量 WAV／FLAC 导出在容器 comment 中携带
`echo.source-disclosure.v1`：仅含去重的来源类别，范围固定为 referenced_sources。
WAV 使用标准 LIST/INFO/ICMT，FLAC 使用 comment；PCM 不变，不携带路径、来源 ID、私人说明
或提示词。未标记表示未知，不是实录认证；声明不具签名认证能力，外部转换可能移除元数据。

导出开始时捕获类别，记录发布时在同一 Catalog 事务中核对；类别变化时不写矛盾的导出记录，
提示重新导出。批量恢复沿用落盘的原声明，旧恢复项缺少声明不能被误报为已披露成功。
重新导入支持的声明时保守标为整个文件，并区分文件携带与用户声明；用户校正／清除写入追加
台账并优先于嵌入值，刷新源元数据不得复活已清除标记。未知版本／坏格式不被猜测成有效来源。
该切片完善外部文件往返；模型候选、采纳及执行证据仍归后续生成执行职责。

### 2026-09-20：记忆、素材与现有编辑工作区

- `sound_items` 负责记忆／全局素材的用户收集身份，引用真实 `AudioAsset` 或独立 `SoundAssembly`。
  原资产 ID 保持不变；已保存编排使用其自己的稳定身份，保存聆听版本不制造假的 Original。
  收藏、评分、声音集和聆听状态使用统一声音条目身份；旧原录音、调整与 Analysis 字节不改写。
- 素材可以在全局复用，也可以只归属于项目。文件导入后受管保存，已经被项目引用的素材不会被
  当作可删除的渲染缓存。取消收集只改变浏览身份，不删除素材字节或破坏已有项目引用。
- 编排记忆的每个聆听版本固定一个已完成的混音及其精确 provenance；混音存放在 Catalog
  旁的持久媒体目录，和可重建 cache 分开。编辑草稿／保存工程不会悄悄替换记忆库聆听版本。
- 沿用现有声音空间、单音处理和编排工作区。声音空间承接记忆库；编辑器内提供本项目、记忆库、
  素材浏览与独立试听；全局素材页复用同一来源与分类数据。已有 AI 事件、关键词和用户校准作为
  可解释查找依据，分类不是现场事实，也不引入第二套推理调度器。
- 编排片段检查器展示来源名称、身份、区间与固定版本。精细处理必须明确是修改来源记忆还是
  当前项目的处理版本，返回编排保留当前文档、选中片段和时间位置。

### 2026-09-20：组合回归与 AI 检索边界

本轮暂停扩展产品能力，验证复杂编辑、异步取消、保存重开、输出一致性和实际本地推理。
文本与 CLAP 仍使用独立、精确的向量空间，不把不同模型的余弦分数当作可比较的置信度。
已失联或内容身份过期的 CLAP 索引不参与搜索。模型标签和自然语言检索仍是辅助线索；
本轮真实夹具暴露了事件误判及融合检索对双索引素材的偏重，不能据执行成功声称质量普遍达标。
简单平均融合通道会改善单索引旁白，却降低另一部分非语音查询质量，因此不纳入产品。
后续检索质量校准需要覆盖语音、非语音和中英文的独立标注样本，保留本轮失败案例。

CLAP consumer 固定到 SDK 修复 `129ce3a30518bf85980d89e130420fe8f52530f1`，补齐
`infer.audio.embedding@20260815.2` 的精确 schema 登记。旧库中因 SDK 返回
`consumer_core_unsupported (ContractMismatch)` 而失败、且仍缺少有效音频索引的任务，
在原有任务身份上恢复一次，并在任务 payload 保存 `clap_schema_retry` 标记。
再次失败、其他错误、已取消或已建立索引的任务不自动重试；原录音和已有向量不改写。

## 3. 技术架构

### 2026-10-04：原 Echo CLI 的无 GUI 编辑首阶段

完整命令行能力属于原 Echo 产品，复用原服务，不维护另一份媒体 kernel 仓库。
先交付单源 gain/trim/linear-fade 的 preview/apply、持久会话重开与 WAV 导出闭环，
覆盖矩阵固定在 `apps/echo-cli/README.md`，未暴露的多轨、复杂效果渲染、历史恢复、
批量、其他格式与 Library 操作不得被宣称为完整 CLI。

`headless_editor` 只提供显式 intake/resume 与严格请求入口，私有 `LibrarySession`、
`editor_tools`、Catalog CAS/receipt、项目快照和待发布恢复继续拥有业务语义。
Rust `echo-bridge::render` 只创建独占候选文件，通过现有 AudioExporter 渲染；
完整保存图必须等于 identity 加受支持控件，不能静默舍弃复杂效果、曲线或时间线。
已完成/待恢复回执复用原逻辑，不因首阶段渲染能力较窄而重新渲染或拒绝重放。

Qt stdio 与 CLI 在 bootstrap 前取得同一 `.editor-host.lock` OS 排他锁，随会话保留，
不删除锁 inode。CLI 不以 cwd 模拟项目环境；独立工程相对 Original 按 Catalog 根目录
解析，原件与别名保护在实际发布前仍由原服务复验。新 root 必须独占创建，resume
先只读核对工具身份，拒绝普通 GUI/Library 工作区；旧 Qt lock 被保守拒绝。

静态能力发现不访问 Infer。显式 `--check-infer` 仅核对官方 SDK 的 Core 契约，
不代表单项模型可用，也不创建推理任务；无 Runtime 的 CPU 编辑仍可运行。
Cargo CLI 路径保留 FFmpeg/C++ 原引擎和固定 SDK，去耦 GUI，不假装 Mac 验证等于
Linux 验证；Linux 的实际编译、依赖、链接与进程闭环必须另记证据。

### 2026-10-05：原 CLI 的共享低切与参数均衡闭环

单源 CLI 在既有 preview/validate/apply、CAS/receipt、持久重开、项目交接和 WAV
交付链中增加 Low Cut 与六段参数 EQ。参数以原有整数 Hz、Q/100、gain/100 单位
进入共享 AudioExporter 与 effect chain；不维护第二套滤波器或简化 DSP。
保存图只能与 identity 加当前受支持控件完全相等时由 headless 渲染，其他效果、
曲线、遮罩或时间线继续显式拒绝，不因为 tone 编辑而被清除。EQ 是有界完整六段
快照；遗漏保留，bypass 保留 authored 参数，禁用参数仍验证。
新增可选字段不改变旧请求的规范字节或已完成/待恢复回执。Qt stdio 与 CLI 使用
同一参数合同，真实合成输入的频率响应、保存重开和交付由聚焦 consumer 验证。
能力矩阵仍在 `apps/echo-cli/README.md`；完整多轨、任意效果图和异步任务仍未暴露。

### 2026-10-06：原 CLI 的单源多段编辑消费闭环

既有 `EditTimeline`／`SourceEditPlan` 的 source-order 区间进入原 CLI 与 Qt stdio
的同一 validate／preview／apply／export 合同。严格完整九字段 `segments` 快照只以
Original 毫秒描述可听、静音、隐藏、段内增益／淡化曲线与间隔；省略保留已保存意图。
trim 与显式替换由 domain 一次完整重建，保留并复验全部效果、遮罩和来源锚点，不以
顺序修改或清空旧时间线规避约束。不同时间坐标、重排、外部素材与多轨不是此单源入口。

Qt preview 显式消费 proposed rows，Rust/CXX 复用原 native plan；未支持的效果图
仍由完整 equality admission 拒绝。实际发布前以 planned duration 独立核对 delivery
PCM frames，末帧重采样只允许一帧舍入。两种有界 transport 同步为 64 KiB，可承载
全部 128 段；现有 Catalog receipt envelope 扩为 128 KiB，避免渲染完成后最大合法
pending job 无法持久化。旧请求 canonical bytes 与旧 prepared/completed recovery
保持兼容。相邻回归与合成 consumer 覆盖九字段映射、三种曲线、隐藏／静音／间隔、
重开／工程交接、CAS、取消、原件别名和发布失败恢复，不新增 DSP 或 SQLite owner。

### 2026-10-05：原 CLI 的共享交付规格闭环

原 CLI 与 Qt stdio 的 saved-state `export` 复用现有 `AudioExportProfile`／
`AudioExporter` 六格式交付 owner，严格可选 profile 接入真实编码器发现、输出重采样／
单双声道、格式精度、有损码率、候选核验与 Catalog 来源记录。缺失编码器在候选／receipt
创建前返回 `encoder_unavailable`；发现仅声明 linked FFmpeg encoder presence，不冒充完整
平台验证。预览仍为 48 kHz 双声道 PCM24 WAV，交付选项不改变保存图或 DSP 精度。
有损帧数／响度／峰值描述编码前交付 PCM，容器 priming／padding 仅有界容忍。

profile 与请求身份、待发布 job 一同持久化；省略字段保留旧 canonical request bytes。
旧 prepared/completed receipt 沿现有恢复 owner 重放，不要求重新具备编码器。
发布前探测实际 codec／container／rate／channels／lossless bit depth，再沿原 no-clobber、
Original 别名保护与 CAS／provenance／receipt 原子边界交付，不新增 SQLite 业务入口。
三秒确定合成信号覆盖所有可用格式、采样率、有损码率、原件保护、取消清理、非默认规格
发布失败后重启恢复，以及 Qt／CLI 实际样本对比；这不是吞吐、长文件或平台认证。
Qt PCM16 实测暴露既有 JSON 浮点解析使首次／重放收据峰值相差 1 ULP，shared bridge
启用 float_roundtrip 保持原始测量值重放精确；不改请求字段、旧哈希或存储 schema。


### 2026-10-04：AI 编辑的发现、预检与显式提交

`--editor-stdio --capabilities` 在创建会话/读取输入前返回静态能力，声明每条命令的
必填/可选字段、真实参数单位/范围和副作用。保留既有 `gain_centibels` 字段名与 DSP
语义：100 个整数单位等于 1 dB，-600 为 -6 dB；不按字段英文名称猜测另一换算比例。
snapshot 增加当前可编辑控制、源时长、timeline/效果约束和未决发布状态。

新增只读 `validate` 复用与 preview/apply 相同的完整 graph 构造器与 base 校验，
返回规范控制、拟定时长、完整图 hash；不创建音频、缓存或 authored revision，也不宣称
验证了原生处理可用性或听感。真实 preview 从经校验 base 和实际 native job 控制重建
拟定 graph hash。apply 可选 `expected_graph_hash_blake3`，若待提交参数与审阅图不一致，
整笔拒绝且不消耗 key；匹配后的 CAS、追加和收据仍同事务。缺省新字段时保留旧规范
请求字节/哈希和已保存收据重放。Shape 的现有操作和接纳边界不改变。

已知 gain/trim/fades 修改可通过保留旧控制、基于当前 base 再次预检并提交新 key 来反向
应用；这不是任意图历史恢复。完整保存历史/撤销需另行区分 source 与 project-scoped
revision，并设计精确历史预览；本片不引入新的执行平台、模型或外部服务。

### 2026-10-03：素材编辑阶段的固定工程回传

Shape 等消费者可以将 Echo 作为素材编辑阶段：固定输入 revision/字节，调用现有工具编辑，
必要时交给人工保存 `.echo`，再把确认的保存版本交回无界面执行。新增
`--editor-stdio --project PATH --project-hash BLAKE3`，先流式复制到新锁定工具 root 内的
私有候选，校验实际复制字节，再复用 portable-project 解包；GUI 的并发原子保存不会改变
这次选定输入。只支持当前 schema、无恢复 sidecar、恰好一份 source 且无任何编排历史的
保存工程，拒绝继承整个 tool namespace。新 session identity 与 input project hash 同事务，
完整 graph/来源声明/资源保留；原工程与 GUI 工作目录不附着、不改写。关闭重开使用原
tool root，输入工程被移动后仍保留来源关联和收据；再次导入是新的独立会话。

Echo 导出仍是候选结果。消费者固定素材 head 和操作 draft，验证输出字节/音频契约，
显式接纳时做 CAS 后才推进下游；重复返回复用已登记的工具 key/hash 收据，取消不接纳。
本轮 Echo 不获得 Shape 数据库权限，也不实现 Shape 的候选持久化/下游接受事务。
人工未保存草稿不可回传；保存完成不是自动接受。PCM24 WAV 与只支持 PCM16 的消费者
必须有显式格式支持或转换契约，不能仅改标签。本片未增加实时 cancel，原有 render deadline、
prepared 收据恢复和 Original 不覆盖规则继续适用。

### 2026-10-03：工具保存状态的人工接力副本

`handoff` 只生成新的独立 `.echo` 工程副本，不把工具 root 交给 GUI，也不代表共享草稿。
仍在独占工具锁与串行命令内核对完整 base 和实际源字节；有未决导出或交接时拒绝新修改。
沿用 portable project 的流式备份、资源校验与重开，只在候选库删除工具 namespace，
先在工具私有 root 中完成备份、净化与 VACUUM，避免崩溃把未净化库遗留在目标目录，
再跨卷流式复制净化字节至目标候选；只排除 `cache/tool-previews`，保留其他工程资源、
来源声明和调整历史。原工具的源图、既有收据与缓存保留；Catalog 仅追加交接收据。目的地采用 hard-link 新文件
发布；候选＋prepared 收据先持久化，失败真实报告已发布/未决状态，原请求可恢复。
GUI 通过现有 `--project` 解包到新 GUI root；后续人工编辑不会回写工具会话。
打包为同步流式文件操作，本片不宣称异步取消或自动追踪人工续作。

### 2026-10-03：工具的源时间裁切与淡化组合

在兼容 gain-only 请求与既有 key/hash 收据的前提下，preview/apply 增加可选的
`trim` 和 `fades`。trim 使用不可变原件的绝对毫秒坐标；fade 使用保留源窗口边界的
毫秒时长，保留现有曲线；未指定字段保持当前保存值。组合必须在同一请求验证，
避免先裁切后调整 fade 时产生不可保存的中间状态。仅允许对单段原样 timeline 改变
trim；已有多段、静音、隐藏、间隙或分段增益时拒绝，不能静默抹去用户编辑。
效果遮罩、冻结锚点等仍由完整 domain 构造器校验，不自动裁掉来源声明或效果。
旧请求省略新字段时保持原规范序列化字节，故历史收据可在新程序中重放。

### 2026-10-03：独立单音工具会话

桌面可执行文件增加 `--editor-stdio`，在 GUI 初始化前进入串行 JSON-lines 服务。
只从显式音频新建、或恢复带 tool marker 的持久私有会话；工具目录与 GUI 恢复目录为
兄弟目录，避免被 GUI 正常关闭清理。共用 `session.lock`，拒绝
附着普通 GUI／Library 会话。首批仅绝对增益：完整 saved graph 与源字节 hash、资产、
会话和 revision 构成基准；preview 复用原生准备／DSP／编码而不追加 authored revision；
apply 的精确 CAS、追加与 key/hash 收据同事务。其他 graph 字段保持原值。

导出固定 48 kHz 双声道 PCM24 WAV，只创建新文件。同目录独占候选经实际验证、sync
和 prepared 收据持久化后以 hard link 发布；无覆盖式 fallback。最终 provenance 与收据
同事务。存在未决导出时禁止继续修改或导出；重放原请求可恢复，已存在目标必须同时
具备候选文件身份与字节证据，不能仅凭相同 hash 认领。非 Unix 平台暂不能自动认领
崩溃前已发布文件，须明确报告未决状态。正常退出保留会话和收据，preview 属可重建 cache。
恢复要求无 journal/WAL/SHM 的静止 Catalog；事务中强杀留下 hot journal 时返回
`session_recovery_required`，本切片不自动恢复或移除 sidecar。
同步渲染仅支持每次请求 1–30000 ms 的截止时间，不宣称实时 cancel／GUI draft／多轨编辑。


### 2026-09-26：本地音效与配乐素材候选

声音编辑器增加显式的短音效／环境底声与配乐生成入口，模型执行由 Infer 独立的音效生成能力负责，
不借用旁白或转写 Intent。首批请求限制为 1–30 秒、500 字符提示；每次只生成一个候选，
最多保留三个供分别试听。候选暂不进入 Catalog，关闭或废弃后不自动采纳；采纳固定已试听
的字节，保存实际提示、时长、种子、模型构建和执行身份，并强制附带 AI 生成来源标记。
项目内默认仅归项目，全局素材收集显式选择；不覆盖录音或自动替换已保留的记忆版本。

`generated_audio` 统一拥有暂存结果与持久素材的原子接纳，保留原旁白 API 与旧生成记录格式。
界面共享候选生命周期，但旁白和声音素材各自保留独立控制器实例、请求验证与生成入口。
声音素材通过 `model_choice` 选择 Small-SFX、Small-Music 或 Open Small；请求与 Job Intent 均沿用 `audio.generate_sound`，实际路由与执行身份由 Infer 负责。配乐单独记录 `music` 来源用途与素材分类，旧 schema 1 旁白及 schema 2 音效
回执保持可读。Open Small 上限为 11 秒，仅在本机访问与执行验证通过后提供可用选择；
没有权限的模型不得自动接受协议、替换为别的模型或回退到远程生成。
提供可编辑的中英文场景预设；循环接缝、无缝延长不属于本切片的模型质量承诺。模型及真实 Runtime 请求必须通过本机验证后，才交付可用入口。

生成交互保留音效与配乐各自的会话草稿，明确提交输入框里尚未失焦的秒数。
候选区与底部操作保持稳定，内容在小窗口内滚动；试听显示播放位置，每个候选独立记录
实际播放后的试听状态，拖动进度本身不构成试听。关闭按钮明确废弃未保留候选；后台已经
提交的计算可能继续完成，其结果仍被丢弃，期间不允许重复开启同类生成任务。

### 2026-09-26：中文声音提示词准备

声音生成先显式调用 Infer SDK 的版本化提示词准备：英文不调用文本模型，中英混合或中文
通过本机 Qwen3.5 4B 忠实转换，不扩写声音、乐器、否定条件或场景。输入统一空白后作为原文
保留，同一原文和端点的候选／新种子重试复用已完成准备；修改原文必须重新准备。
新生成与缓存复用必须通过当前规则的生成校验，拦截常见禁用类别的增删或扩大范围；
旧规则记录仍可读取，不能直接用于新生成。这不证明任意语义完全等价，候选仍须试听采纳。
准备与声音执行是两个独立阶段，失败不静默回退。停止准备后不得自动提交声音任务；已提交
计算可继续完成，但结果不会进入候选。声音失败保留有效准备和已有候选，允许再次生成。
Schema 3 来源记录保留原文、有效提示、规则版本、文本 Job 和声音 Job；旧旁白、音效记录
保持可读。音频请求仅通过 model_choice 选模型，保持本地、离线、无 fallback、零远程成本。

### 2026-09-26：编辑输入与保存边界

保存、试听、导出、片段切换和撤销等显式操作先提交当前输入，再判断脏状态或读取编排快照。
检查器中的秒数、淡化数值不能只更新屏幕而遗漏于工程；切换片段前完成旧片段的输入，避免
把值应用到新选择。自动恢复只保存已经提交的编辑，不打断正在输入的数字或制造逐字撤销。

### 编辑流程收口（2026-09-22）

主窗口离开单声音编辑前显式处理未保存调整：保存成功才继续，放弃仅还原草稿，取消保留
当前编辑；关闭窗口同时保存多轨工程草稿，不替换记忆库的聆听版本。
`UnsavedEditDialog` 负责离开确认，实际保存仍由编辑器持有。素材试听固定到被试听来源，
不随列表选择变化；“添加声音”展开并聚焦素材搜索。生成旁白采纳后可直接定位素材，
项目内生成默认仅随项目保留，全局收集显式选择；素材行持续披露 AI 来源，完整生成记录
按需展开。上述改动不改变 Original、调整 revision 或已保留混音的身份。

### 2026-09-22：持续试听中的轨道混音

固定来源、片段位置和处理版本的试听允许在播放中调整轨道音量、声像、静音、独奏及主音量。
控制快照有界、合并到最新值，只在 producer 的块边界接收；设备 callback 仍只复制音频。
参数用 10 ms 渐变衔接，保留当前播放位置与已有有界缓冲，不重新准备来源。轨道电平显示
producer 侧推子后、主处理前的立体声峰值；它受预读缓冲影响，不冒充设备输出时刻的测量。
拖动中的值是临时试听状态，松手才写入草稿并形成一次撤销。撤销与重做同样可在试听中生效。
来源、片段或 limiter 设置改变仍使试听计划失效；参数更新不修改 Original、固定来源版本或
已保存的记忆聆听版本。持久化继续使用现有混音字段，本阶段不扩展项目格式或引入新模型。

### 2026-09-22：编排标记与命名区间

`SoundAssembly.markers` 保存最多 256 个用户命名的时间点或区间，使用独立 UUID 和编排毫秒
坐标；旧文档缺少此字段时视为空。标记属于工程注释，不是音频来源或 AI 分析，不参与 DSP。
它们随工程版本、撤销和便携项目保存；不会改变音频时长、Original 或记忆库聆听版本。
移动、裁切或波纹删除片段时，标记仍固定在编排坐标，避免把用户命名的时间悄悄重新解释。
标记时间限制在四小时内；缩短音频后超出音频的标记保留并提示，不提供无效区间试听。
编辑器提供标记列表、时间尺位置、前后导航和命名区间循环试听。标记名称变化不中断播放；
当前试听区间的边界变化则使原试听窗口失效。持久化沿用编排 JSON，不新增数据库表。

### 2026-09-22：文字批量编辑与语音间隔复核

文字面板支持搜索、逐条勾选和批量隐藏／仅保留勾选声音。每次批量动作先合并重叠的原始时间
区间，完整校验后一次发布到现有源编辑草稿，只有一个撤销步骤；不修改原始音频或转写证据。
仅保留不恢复此前隐藏的声音；空输出和超过 128 段的操作整笔拒绝，不截断或重置已有编辑。
搜索、证据、显示粒度或编辑版本变化时清空勾选，防止过滤列表之外的隐含删除。

语音间隔候选只来自有时长的对齐单元之间，重叠单元先形成语音覆盖；零时长单元作为阻挡
边界，不能凭缺失时长推断可删除区间。候选保留两端余量，支持最小时长过滤、原声带上下文
试听和手动采纳。它是 AI 时间证据的编辑辅助，不是静音／无用声音判断，环境声可能仍在其中。
此切片复用已有 Infer ASR／对齐合同，不增加模型、库后台任务或新的持久化事实类型。

### 2026-09-22：短爆音检查与局部修复

去爆音局部作用前，固定延迟环同步原声、处理声和来源时间；旁路、重置与尾部补偿沿用同一时间轴，实时回调不分配内存。

用户显式检查最多五分钟的 Original 选区，后台复用现有 `DeClickProcessor`，比较其延迟对齐
后的输入与输出，返回有界疑似短爆音列表。它是确定性修复算法的候选，不是 AI 分类或缺陷事实；
乐器瞬态也可能命中。扫描保留声道信息、原始时间及两端真实解码上下文，最多显示 256 处，
取消和来源／检测参数变化后不得采纳迟到结果。分析只用固定解码块与短历史，不缓存整段 PCM。

选中候选可以定位、带上下文试听原声，并显式添加去爆音的局部作用区间。新节点置于效果链
起始处；已有启用的局部去爆音只增加区间，不缩小原作用范围或改写参数。全局已启用时不重复
添加；已有旁路局部设置时要求在效果面板复核，不自动唤醒其旧区间。最多 64 个效果作用区间，
超限整笔拒绝。一次采纳形成一个可撤销草稿动作，沿用现有修复参数和效果遮罩持久化，不改
Original、已保留聆听版本或项目格式。调整后试听／导出继续使用同一效果执行链。

### 2026-09-20：编辑自动化与项目内 AI

按编辑反馈、可编辑自动化、文字/语义操作、候选修复的顺序交付。片段音量包络以准备后来源
时间和 centibel 为持久坐标；移动、分割与裁切不重新解释曲线。旧工程没有包络时保持原声音。
试听与导出共享包络执行，自动闪避只生成用户可编辑、可旁路、可撤销的曲线，不冒充人声分离。

准备后的来源按真实媒体内容、完整处理参数和执行版本复用，片段位置与混音参数不使其失效。
缓存由会话拥有，写入完成前不可命中，取消与失败不得留下半成品；按资源大小清理不再使用的
条目。长工程先提供有界选区试听，再演进共享混音计划的分块播放，不能把离线试听称为实时混音。

项目内 AI 为用户显式动作，结果随当前工程保存，不因独立编辑而启动全库扫描。转写/对齐与
语义检索复用 Infer 的既有合同；文字选择映射回真实源时间，低粒度证据不伪装成逐字对齐。
新增神经增强和源分离需要独立的 Infer 音频结果合同、真实模型评测和候选采纳流程。
每个里程碑以真实编辑、撤销、保存重开、取消和音频交付验证收口。

### 2026-09-21：共享混音执行与分块试听

`AssemblyMixer` 在生产线程按固定 4096 帧执行片段来源、音量包络、声像、轨道混合和 Master
limiter，离线导出与流式试听使用同一分块边界和执行状态。`AssemblyPlaybackSession` 只预混
16384 帧（约 341 毫秒），设备回调只读取固定环形缓冲；不再先生成整段混音 WAV。
已预处理的 PCM 音源由 `PreparedPcmReader` 在混音线程内直接分块读取，避免每个片段
重复创建解码线程和完整 DSP 会话；其他格式保持原解码路径。覆盖 8 轨、256 个重叠片段、
长时间空白、连续定位、截断音源及试听／导出一致性。
首次试听仍须准备各来源的固定处理版本，后续使用内容缓存。活跃试听引用的来源全部固定保留，
包括尚未播放的片段，导出后的缓存清理不能删除它们。参数编辑仍停止旧试听并准备新文档，
本切片不提供播放中修改混音参数。定位通过关闭读取、清空旧缓冲并重置 DSP 状态执行；
缺失来源和解码错误返回界面，暂停和播放结束后的生产线程休眠，不持续轮询。

独立编辑与记忆库窗口共用 44 px 自定义标题栏、图标导航与选中指示。独立窗口顶部的模式、
撤销、重做、打开、保存和导出采用图标，保留工具提示与无障碍名称；编辑历史仍由当前工作区拥有。

### 独立编辑

`--edit` 与 `--project` 直接进入独立编辑窗口，复用单音处理、多轨、试听与导出。
每个窗口使用私有工作目录、项目 Catalog 和缓存，不打开全局记忆库、不登记扫描根目录、
不启动 Library worker、自动转写或语义索引。Catalog 在这里仅是工程持久化格式；
素材的接纳、波形生成和工程保存由独立编辑会话显式发起。

`.echo` 工程是带版本标记的 SQLite 快照，分块携带项目拥有的素材和处理文件。
工程内使用相对路径；重开先校验并展开到新的私有工作目录，原工程直到显式保存才更新。
保存通过同目录候选文件完成后原子替换，原始输入文件永不覆盖。独立编辑保留未正常关闭
会话供恢复；正常关闭前必须处理未保存修改。记忆库身份不会因编辑或保存自动产生。
独立编辑首版支持打开音频、工程保存/另存、单音与多轨编辑和音频导出；AI 自动分析保持关闭。

2026-10-02 的正式工具入口先交付已保存状态的只读闭环：
`echo-cli edit inspect --session <现有独立会话目录>` 消费 desktop bridge 的
`editor_commands` typed facade；`edit capabilities` 仅声明已支持的 `inspect`。
返回素材内容身份与最新调整 revision、活跃编排 revision 与其固定来源 revision，
时间统一为毫秒，哈希是 Catalog 已记录身份而非本次重新验证。该紧凑投影不表示完整处理文档。
入口不接入 GUI 内存草稿、不读取全局记忆库、转写或凭据，也不启动准备、试听或导出。
Catalog owner 以只读模式附着；缺失、非独立、旧版和未知 schema 均结构化拒绝，
不创建目录、迁移或写入会话标记。首版要求无 journal/WAL/SHM sidecar 的静止 rollback-journal
Catalog；读取文件头后、SQLite 附着前拒绝 WAL，调用期间不得替换数据库或切换 journal 模式。
`apply`、`preview`、`export` 仍待各自生产入口与取消、发布回执合同形成后独立交付。

### 2026-10-03：工具诊断与单音版本前提

本轮没有把可写命令直接接到另一进程的 Catalog。独立窗口目前由 C++ `QLockFile`
持有会话锁，草稿与撤销由 QML owner 持有；Rust `echo-bridge` 现有边界只提供探测、
波形、频谱和分析 proxy，正式导出仍由 Qt `RenderExportController` 协调 native renderer、
Original 检查、候选发布和 provenance。仅开放旧 session 方法或另写 SQLite 入口会丢失
这些所有权，不能把 MemorySink 或读取数据库后的参数模拟当作正式工具闭环。

先交付两个可用前提：`edit inspect --diagnostics` 在原只读入口上追加已保存的
trim/fade/gain 摘要、素材文件元数据状态和保守的会话锁观察。它只返回文件名，不读取
音频字节；相同大小的文件仍标为未验证，锁存在或不存在都不授予写权限，GUI 草稿仍未知。
单音 GUI 保存使用明确的 expected adjustment revision（0 为未调整 Original），与追加
revision 处于同一个 Catalog 事务。外部刷新不会替换脏草稿；基准版本不随 undo/redo
倒退。冲突保留编辑和历史，取消重载无副作用，重载先验证目标再采纳，失败不广播选择刷新。
Library 编辑投影独立于 Original Tape 的版本 0 试听投影；浏览原件后进入编辑也使用最新
保存版本。明确重载后才丢弃草稿并以新基准继续保存。

下一条正式可写闭环先只接 `gainCentibels`，保留完整既有处理图，继续复用同一 live editor
owner 与 native renderer。最小合同必须包含 asset/content identity、saved revision、
working-draft revision、request key 与规范化 request hash：preview 不改编辑事实并能取消；
apply 在当前草稿上校验两种基准，形成一个可撤销操作；重复 key 仅在 hash 一致时复用明确
收据，跨进程重试需要持久收据。export 固定已接受 revision，先验证候选，再在实际发布前
检查所有 Original 路径及别名，并只创建独立新文件；文件已生成但 provenance 失败必须给出
可恢复的部分收据。人工接管、失败与重试沿同一 owner，不能静默另开可写会话。
这些 mutation 能力尚未实现，`capabilities` 继续仅声明 inspect，本轮不引入 IPC 平台。

### 多轨编辑交互的细化

2026-09-21 的编排编辑里程碑增加暂态多片段选择，保留一个当前片段供精细检查器使用。
成组移动、跨轨移动、复制、分割和删除整体提交，一次操作只有一个撤销步骤；来源版本和包络
仍锚定准备后的源时间。波纹删除移除所选片段时间区间的并集，可明确作用于选中轨道或所有轨道；
跨越区间的其他片段保留左右来源区间，间隙不被额外吞并。全部删除、超出片段容量或时间边界时
整笔操作拒绝。选择不成为新的持久化分组，不改变旧工程格式。

反复试听的会话生命周期同时收紧：音频设备继续复用，旧会话只保留到正在进行的回调读取结束，
再由主线程回收；停止后仍有短暂回收任务，完成即关闭。回调不执行分配、引用计数或析构，
避免长时间编辑把所有历史解码器及音频缓冲一直保留到窗口退出。

- 在现有 `SoundAssembly` 模型内补全直接操作：片段移动、双边裁切、淡入淡出手柄、
  片段端点／播放头／时间网格吸附、分割、相邻复制、同轨闭合空隙与显式交叉淡化。
  一次手势只产生一次撤销记录；来源区间和四小时编排上限始终有效。
- 轨道控制区固定，标尺、网格、播放头与横向滚动共享坐标；素材栏、检查器按需展开。
  异步原始波形按固定来源版本的编辑段映射到片段，包括裁切、隐藏、静音和间隔。
  该波形是来源概览，不声称是实时效果输出；混音仍使用已固定版本的原生离线渲染。
- 编辑器保持用户命名、内嵌标题或文件名；后台分析不能将片段改名。模型事件分类明确标作
  AI 识别。真实 MP3 验证同时覆盖流起始时间戳归零和不足一毫秒的已知时长取整尾差；
  更大的解码缺帧仍由严格的导出帧数检查拒绝。
- 预览绑定作者文档内容；修改、切换项目或退出工作区时终止旧试听。保存工程不能使旧预览
  自动变成当前版本。来源波形队列只有一个活动读取，结果只投影到当前项目。
- 开发调试可以获取有来源和许可的音频，并用 Infer Runtime 独立的本地操作身份生成明确标记
  的合成素材，记录请求、模型／作业身份与文件哈希。调试生成与产品生成入口分别验证；产品入口遵循来源披露和候选采纳合同。

### 2026-09-20：频谱精修与传统编辑能力

产品呈现保持记忆导向，编辑能力以传统音频编辑器的可操作性、试听一致性和交付可靠性为目标。
本次将原有固定衰减框升级为精确频谱修复：独立的时频选区、逐区选择／移动／删除、时间与 Hz
输入、可调衰减和双轴羽化、显式谐波扩展、原始频段监听和修复区间试听，均复用现有非破坏性
区域合同与草稿历史，不新增像素坐标或不可重建的缓存事实。

频谱细节从当前源时间窗口重新解码，按实际 FFT bin 映射为线性或对数频率轴；支持频率聚焦、
瞬态／音调分辨率与显示动态范围。屏幕图像只描述来源，选择与音频处理始终使用源时间和 Hz。
后台任务有界、可取消，过期结果不能投影到新来源或新视窗。原始频段监听是暂态诊断，不写入版本。
草稿频谱参数必须同时进入编辑试听、响度测量和已保存版本的离线交付，任何参数变化使旧结果失效。
修复资料库 SQL 投影遗漏频谱参数的问题，保存重开必须恢复完整调整图；后台元数据更新不得重置同一
来源版本的未保存草稿。

后续独立里程碑仍包括上下文修补与克隆、音符级音高校准与保调时间伸缩、
轨道效果链和自动化。现有移调、底噪扩展器及矩形衰减不能冒充这些能力；每项以实际编辑、试听、
保存重开和交付验证收口。

### 2026-09-20：噪声样本学习与频谱降噪

频谱工作区增加按需展开的噪声修复检查器。用户显式选择 0.1–30 秒的纯底噪区间，
从 Original 学习 48 kHz / 2048 点 Hann STFT 的平均功率谱；捕获样本本身不启用处理。
学习结果、来源区间、算法版本和降噪参数随原资产调整版本保存，旁路、清除、撤销与重开均可恢复。
旧版本没有噪声样本时保持原序列化字节，不迁移原始媒体。

降噪采用有最大衰减下限、频率和时间平滑的频谱功率估计，放在原始频谱修复阶段，
与手工区域衰减组合。双声道共用增益以保持相位与声像。频谱窗口在首尾补齐重叠并丢弃填充输出，
避免起始边界的归一化放大，保留逐帧来源位置和原长度。编辑试听、响度分析、单文件导出
及编排中固定版本的准备使用同一执行路径。被移除声音的监听只使用原始源与暂态差值滤波，
不写入调整版本或交付文件；参数、来源或页面变化使旧诊断试听失效。

样本分析有界、可取消，完成结果只能回到发起它的来源与草稿；原录音永不覆盖。
该能力针对稳定底噪，界面明确提示样本中的人声可能被当作噪声衰减，不声称能修复缺失内容、
智能分离动态背景或执行音符级修音。

```text
┌──────────────────────────────────────┐
│              Qt / QML                │
│ UI / Audio Space / Waveform / Info   │
└─────────────────┬────────────────────┘
                  │
            C++ Application
                  │
        ┌─────────┴──────────┐
        │                    │
   Audio Engine          Rust Core
   C++ / DSP             Memory Engine
        │                    │
 decoder/playback        catalog/index
 render graph            provenance
 effects                 jobs/search
 waveform                inference intent
        │                    │
        └──────────┬─────────┘
                   │
       Infer Build local control plane
 admission / policy / scheduler / deployment
                   │
       MLX / ONNX / whisper.cpp / Cloud
```

### Qt（UI / Library / Waveform / Inspector）

- Qt Multimedia 只负责设备 I/O（`QAudioSink` 回调式 API），audio graph、waveform、effect pipeline、seek/cache 自己管理。
- **Qt 6.11 实测约束（2026-08 验证）**：`QAudioSink::start(QIODevice*)` 拉取模式在 CoreAudio 后端失效（Active 后直接 Idle，从不调用 readData）；`QAudioSink::stop()` 后重复 dispose 会崩溃。正确用法是**回调式 API** `sink.start([](QSpan<float>){...})`，且**单个 sink 全程复用**（suspend/resume 代替销毁）。
- 因此播放引擎对设备输出**统一立体声 48kHz float**（mono 由 resampler 上混、stereo 直通），设备格式保持稳定；canonical PCM 表示仍是 channel-preserving。

### C++（Audio Engine）

- FFmpeg 集成（decode/encode/filter）
- PCM buffer、ring buffer、waveform pyramid
- sample-accurate seek、resampling
- DSP graph、实时 effect 处理、播放引擎

### Rust（Memory Engine）

- library scanner、asset identity
- SQLite catalog、metadata、provenance
- 后台 job 系统、analysis 结果
- semantic search、speaker/event 关系
- inference intent submission and result ingestion

### Echo 与 Infer Build 的边界

Echo 是产品和声音记忆的 owner；Infer Build 是共享的本地推理控制面。生产链路按以下边界
演进，Echo 不再自行发展一套模型调度器：

| Echo 负责 | Infer Build 负责 |
| --- | --- |
| `AudioAsset`、Original、provenance、分析证据与用户确认 | admission、App policy、router/scheduler、quota、resource reservation |
| 决定何时提交 `audio.transcribe`、`audio.align`、`text.summarize` 等 Intent Job | 把 Intent 路由到具体模型、worker 和硬件后端 |
| 保存可追溯结果；模型升级后决定是否重算 | 模型路径、Python/worker 生命周期、部署状态和失败重试 |
| 进度、取消和失败状态的产品呈现 | Job/Attempt 持久化、资源仲裁和运行审计 |

仓库内曾用于概念验证的 MLX/Ollama/脚本执行已退出生产链路；Echo 不再扩充模型选择 UI、
物理模型路由、下载器或驻留进程管理。正式接入采用 Infer Build 已有的
`audio.transcribe` / `audio.align` 任务接口，不预建没有消费方的第二套调度机制。

正式 consumer 固定使用官方 `infer-runtime-client`，Git revision 为
`5b2895f9f2ad4ae10ce6eaae8eacec77077d23a6`；Core 身份固定为
`infer-runtime.consumer-core@20260813.1`，能力目录固定为
`infer-runtime.capability-catalog@20260813.1`。Echo 仍以独立、非资源管理员的 `app_id=echo`
调用，既有 managed credential 路径与 ACL 不变。endpoint 只允许显式
`ECHO_INFER_ENDPOINT`／产品设置 development override，或由 SDK 从
`infra.discovery.registration@20260812.1` 发现；没有合法 Discovery 时失败关闭，不猜测固定端口。

SDK 是 Discovery、generation、canonical numeric loopback 校验、proxy／redirect 禁止、Core／
Capability header、credential file loading、HTTP／`error.code` 分类和 Job snapshot 解码的唯一 owner。
Echo 不再持有这些协议基础实现，也不把 bearer token 物化到 Rust/C++/QML 产品边界、设置、日志或
命令行参数。SDK 发现的 manifest 只是连接候选，连接才建立存活事实；Echo 不修改或删除 Provider
manifest。Echo 的后台 worker 只提交稳定 Intent、核验产品约束、记录本地任务状态，并把已净化的
Runtime Job／Attempt／模型构建证据写入 Catalog。四条已迁移路径分别要求精确 capability：
`audio.transcribe` → `infer.audio.transcription@20260814.1`、`audio.align` →
`infer.audio.alignment@20260811.1`、`text.summarize` → `infer.responses@20260812.1`、
`semantic.embed_text` → `infer.vision.text-embedding@20260811.1`。具名 Deployment／Model Profile
路由不自动启用，协议升级也不扩大 App ACL、fallback 或 Provider 可见性。Runtime 不可用不得
阻断扫描、波形、播放或 Library 浏览。

`infer.audio.transcription@20260814.1` 把 `language` 固定为仅在无歧义时存在的 document-level
标量；混合语言的 provider 证据由 SDK 类型化为无区间的 input set，或仅在 provider 提供时使用的
有区间 segments。Echo 不把空标量误判为无语音、不私有解析数组，也不虚构语言时间范围。

2026-08-13 hard migration 的合同测试只使用官方 SDK fixture／fake transport，不把仍运行旧预发布
草案的 daemon 当作新合同成败依据；真实 E2E 必须等 Runtime 切换到上述 Core／Catalog 后执行。
声音事件现由官方 SDK revision `5b2895f9f2ad4ae10ce6eaae8eacec77077d23a6` 的
`Client::detect_audio_events_file` 消费，精确能力为
`infer.audio.event-detection@20260813.2`。Echo 只映射经 SDK 严格验证的 AudioSet
事件、coverage、speech presence、ontology／policy 与 provenance，再核验 Echo App-scoped
Job 和本地约束；不得复制 HTTP／YAMNet 解析或回退到私有协议。

文本理解沿用同一个受管 Consumer 身份，但由独立的 Responses 协议 owner 负责。首个产品动作
固定映射到 `text.summarize`：`audio.align` 成功后，Echo 的后台队列提交有界文字与产品指令，
要求模型返回 contextual JSON，再由 Echo 做结构、数量和长度校验。Runtime 当前未冻结 JSON
Schema structured-output 合同，因此格式不合格必须作为稳定的派生元数据失败记录，不得猜测、
修补正文或回退为裸 Ollama／MLX 调用。成功结果与音频结果一样，必须先核验 App-scoped Job、
local-first／local_only／background／no fallback 约束，再写入分析证据。

自然语言检索继续沿用同一 Echo Consumer 身份，但只增加 `semantic.embed_text` 最小 Intent 权限，
不获得图片、人脸或资源管理能力。Echo 通过 typed
`POST /infer/v1/vision/text-embeddings` 获取 768 维、L2 normalized 的文本向量，严格核验
精确 Core／Capability 身份、App-scoped Job、local-first／local_only／background／offline／
no fallback／零成本约束，以及 provider/deployment/model build 和精确 embedding-space 身份。
当前能力来自 SigLIP2 的文本塔：它适合在同一跨模态空间内提供 provisional 的文本证据近邻，
但不是专为通用 text-text 检索优化的 encoder，也不能冒充尚未接入的 CLAP 音频向量。
用户查询只在内存中短暂存在，不进入 Catalog、普通 metadata 或日志；Runtime 不可用时，已有
literal FTS、Library 浏览、扫描、波形与播放保持可用。

Contextual 产品合同从 2026-08-10 起显式区分“声音速写”和“理解摘要”：声音速写是供声音墙、
胶片带与检查器标题消费的一行短标题，必须沿用文字的主要语言、描述可听见的场景或事件，且不得
复制正文或使用“这段录音／某人描述”等模型元话语。声音速写最多 14 个中日韩字符或 7 个词，
Consumer 对其他方面合格的模型速写执行最终硬压缩；理解摘要是可选的压缩层，不是换写正文：
短文字直接留空，较长文字的摘要也必须不超过 40 个中日韩字符或 16 个词，且不超过来源文字
约三分之一，才用于详情与搜索。没有压缩价值的可选摘要降为空，不连带丢弃其他上下文证据。
两者都属于可重建模型证据，不替代完整文字。合同以内容 schema version 和后台 job revision
共同版本化；旧版本或缺少合格声音速写的 contextual 证据在启动时幂等回填，以新的 append-only
Analysis 覆盖读取投影，不原地篡改历史证据。长录音仍必须先经过后续独立的代理／分段与聚合切片，
当前有界输入不得静默截断，也不提前把尚无消费方的章节系统塞进 contextual owner。

用户校准与 Analysis 必须是两条独立事实链：Catalog 以 append-only revision 保存用户对声音标题、
摘要、事件、情绪、关键词、文字和语言的稀疏修订，模型原始输出及其 provenance 永不回写。展示、
文字检索、语义文档与动态筛选读取“用户修订优先、未修订字段回落到最新模型证据”的有效投影；
再次分析只能更新没有被用户校准的字段。清空字段也是显式修订，恢复模型值则追加一个新的空校准
revision。时间戳片段仍属于模型对齐证据；用户改过完整文字后，UI 不得把旧片段时间假装成精确
对应关系。Catalog `20260813.3` 是这一校准链与详情检查器原位编辑的首个有界切片。

### 个人记忆信息（2026-09-22）

备注、命名地点、描述性时间及原始时间轴上的片段注记属于独立用户事实，以 append-only 修订
保存在 Catalog；独立编辑时随 `.echo` 工程保存，不修改 Original，也不覆盖文件标签或模型摘要。
时间允许近似描述，不推导为精确录制时间；地点允许日常名称，不要求坐标。整份编排可有自己的
记忆信息，但不继承某一个片段的地点；片段的原始信息仍归其源资产。并发编辑按修订号拒绝覆盖。
导出默认排除个人信息；显式选择后，WAV、FLAC、MP3、M4A 将备注、地点和时间写入 comment，
FLAC 另写 LOCATION。源时间片段注记只留在 Echo，避免裁剪、多轨后产生错误的时间锚点；
AI 来源声明保持独立语义并始终随导出保留。本阶段不做地图查找或坐标反查。

## 4. 音频底层

- 不自己重写 codec，直接用 FFmpeg / libavfilter。
- 内部统一 canonical PCM：**float32、48 kHz、channel-preserving**。真正输出时再编码。原始文件永远不动。

## 5. 数据模型：AudioAsset

```text
AudioAsset
├── Original        content hash / path / codec / timestamp / metadata（immutable）
├── Analysis        transcript / speakers / emotions / audio events / embeddings / segments
├── UserState       liked / rating / album membership / metadata calibration（用户事实）
├── AdjustmentGraph gain / eq / denoise / normalize / trim（非破坏性）
├── DerivedRenders  可重建
├── Publications    用户导出的文件与来源版本证据（不由缓存维护删除）
└── Relations       people / place / event（用户逐步确认，append-only）
```

## 6. 分级分析（20TB 级世界的前提）

绝不"导入→所有模型全跑一遍"。progressively enriched：

```text
Level 0  文件 metadata / duration / waveform peaks
Level 1  VAD / basic audio classification
Level 2  ASR
Level 3  speaker / emotion / events
Level 4  CLAP embedding / semantic indexing
Level 5  LLM contextual understanding / memory association
```

首次 import 很快可浏览；ASR 作为默认的后台派生元数据持久入队，但绝不阻塞导入、浏览或
播放。首个 Level 5 contextual 切片只在非空文字完成对齐后持久入队，作为摘要、关键词和
情境提示的可重建派生元数据；历史录音在启动时做幂等回填。其余理解层仍由能力、资源和
用户需要渐进触发；正式接入后由 Infer Build 负责准入、空闲调度和资源仲裁，而不是让 Echo
在导入事务里同步运行模型。

后台分析的产品状态以 Catalog 中的 durable Job、Inference Run 和已接受证据共同投影，不能
用“卡片上有没有文字”猜测。声音墙与检查器必须区分排队、运行、已完成、等待 Runtime、需要
人工处理和 Original 缺失；已完成的阶段与长录音分段结果始终保留，续跑只从第一个缺失阶段
继续。Runtime Discovery／连接、Provider 容量、队列满和 deadline 属于自动恢复错误：Echo 在
Runtime 合同探测重新健康后以有界退避重新入队，不要求用户重导入，也不阻塞扫描、波形和播放。
后台 Worker 的领取与终态转换以进程内递增 revision 通知桌面刷新权威 Catalog 投影；桌面只轮询
这个常量开销的 revision，不周期扫描整份声音库，也不得让已失败任务停留在“正在分析”的旧快照。
认证、权限、协议／合同不一致、模型输出结构校验和源文件错误不得后台无限循环；它们保留稳定
错误码并提供单声音与批量人工重试，其中 Original 缺失必须先完成重连。取消也只允许用户显式
恢复。所有恢复都复用同一个本地 Job 身份与 App-scoped provenance，不复制分析证据，也不把
正文、token 或 Provider 诊断写入 UI 日志。

## 7. 推理能力与模型参考

产品层只依赖能力与证据契约，不依赖某个物理模型。下表是当前验证用候选，不构成 Echo
自己的模型注册或调度路线；模型获取、部署和硬件路由最终由 Infer Build 负责。

| 能力 | 模型 | 说明 |
| --- | --- | --- |
| 主 ASR（说了什么） | Qwen3-ASR 0.6B/1.7B | 52 种语言方言；`mlx-community/Qwen3-ASR-1.7B` |
| 时间对齐 | Qwen3-ForcedAligner 0.6B | word/sentence timestamp，11 种语言 |
| 发生了什么 | SenseVoiceSmall | ASR + language + emotion + audio events（中文/粤语/英文/日/韩，BGM/掌声/笑声/哭声/咳嗽） |
| 谁在讲话 | FunASR：VAD + CAM++ speaker model + 标点 | speaker diarization；用户确认 Speaker A=我、B=孩子 |
| 稳定 baseline | whisper.cpp | minimal install 的转录能力；Core ML encoder 可放 ANE；所有 Python/MLX 模型坏了 Echo 仍完整 |
| 声音检索 | CLAP | audio↔text 同一 embedding space；"找火车声"不依赖 transcript；Transcript embedding + CLAP audio embedding 双索引 |

Effect 策略：传统 DSP（gain/loudness/EQ/filter/compressor/limiter/fade/resample/normalize）CPU 即可，甚至 DeepFilterNet 级别降噪也是低复杂度实时可跑。GPU 只用于 heavy speech enhancement、source separation、de-reverb、neural restoration、大 ASR、audio embedding batch。

过渡期的 `InferenceBackend` 抽象：

```text
InferenceBackend
├── MLX / CoreML / CUDA / ONNX Runtime / whisper.cpp / Cloud
```

业务层不感知底层 GPU。effect graph CPU-first，AI Effect 提交推理 Intent。过渡适配器不得
越过该边界把模型路径、虚拟环境或 worker 生命周期渗入 catalog、core 或 UI。

## 8. UI 原则

- 首屏是 **声音墙**，不是 Timeline 或单条录音的大波形。左侧是资料库、系统集合和声音相册，
  中间以网格并行浏览，右侧是所选声音的详情检查器；“声音带”将当前筛选结果虚拟首尾相接，
  用统一带头连续试听并跨声音定位，但不生成拼接文件、不保存顺序，也不承担编排编辑。双击声音
  仍在中间区域原位进入单声音聆听视图，左侧资料库与右侧详情不退出。
- 声景卡片必须来自真实证据：缓存 waveform、文件元数据和可追溯 AI 分析。AI 可生成可修改的
  标题、文字预览和事件标签，但不得用虚构图片冒充录音内容。
- 声音墙中的波形只承担声音密度、时长与播放位置提示，不承担识别语义：默认卡片约三成半高度
  给波形、约六成半给声音速写、情绪、关键词、文字片段、事件、时间地点与来源信息。文字片段
  与声音速写保持明确的标题／正文层级，不得重新充当标题。卡片放大时新增空间优先披露更多信息；
  只有单声音聆听视图才把波形提升为定位、分段与拖动的主要交互面。
- 声景卡片标题固定使用合格的“声音速写”，其次才是文件内嵌标题与文件名；完整文字永不作为标题
  兜底。声音速写在模型合同内保持一行和短长度，卡片尺寸只决定视觉截断，不把长正文压成伪标题。
  详情中的“理解”只在摘要具有真实压缩价值时展示，短文字允许没有摘要；文字区继续展示逐字内容，
  三种信息不得混用，也不得用“未分析”占位替代一个经过分析但有意留空的摘要。
- 用户层产品语言称 ASR 结果为“文字”；`transcript` 只保留在模型能力、数据类型、协议和证据
  来源等技术语境中。点击文字仍可定位声音。
- Like、评分与相册归用户事实，不是 AI Analysis；文件内嵌时间、地点和标签归 Original 的来源
  元数据，必须标注来源，和模型推断严格区分。
- 单击 asset：右侧快速检查 Waveform / 文字 / Events / People / Metadata；双击 asset：在同一
  Audio Space 中进入 Waveform / 播放 / 文字的单声音视图。Audio Space 的网格与单声音视图都只
  负责浏览、证据检查和试听；恢复性 Adjustment 位于标题栏并列的独立“声音调整”工作区，继承
  当前选中声音，并以显式、可收敛的版本面板区分草稿预览与版本保存，任何浏览行为都不隐式改参。
- “声音编排”与 Audio Space、“声音调整”并列为第三个顶层工作区。它从 Library 选择创建或打开
  一个持久编排文档；左侧管理编排与轨道，中间时间轴直接操作 Clip，右侧检查选中轨道或 Clip，
  顶部继续复用统一的 Undo／Redo／保存版本语法。编排工作区不得接管单资产恢复参数，也不得让
  临时播放准备或导出任务成为 QML 隐藏生命周期。
- 桌面窗口只保留一条与 Shadow 同构的融合标题工具栏：品牌、工作区导航、当前工作区工具、
  设置与原生窗口拖动共享一个 chrome owner；内容区域不得重复绘制第二条伪标题栏。
- 当前集合、结果计数、内容搜索、网格／声音带与卡片密度属于内容呈现状态，沿用 Shadow 的
  系列结构放在中间内容区顶部工具栏，不占用融合标题栏；卡片尺寸滑块以接近目标宽度的列数排布，
  默认应形成紧凑并行浏览，而不是宽卡片。排序与筛选留在跨工作区底部工具栏；Like、评分属于所选
  声音的用户操作，放在画布右下浮动工具栏。浮动工具栏不重复提供“展开”；双击声音进入单声音
  聆听视图，顶部声音带按钮只切换集合级连续浏览，两者不再共用一个胶片图标或交互身份。
- 复合筛选只展示当前资料库真实存在的关键词、情绪、录制年份、地点和事件值；同一类别内任一值
  可匹配，不同类别以及 Like／评分／人声条件必须同时满足。底部筛选以图标为主，避免用派生结果
  名称挤占持续浏览空间。当前“人声”集合与筛选只接纳已有非空 ASR 文字证据的声音，是保守的
  已识别人声集合；尚未完成分析或没有文字证据时，不反向断言录音中不存在人声。
- 左侧栏保持为稳定的资料库、系统集合与相册导航，不持续展开高基数关键词。AI 关键词是所选声音的
  模型证据：完整列表进入右侧详情，卡片只展示少量代表词；模型尚未提供显著性时不得把顺序前几项
  描述成“核心关键词”。情绪同样是声音属性，在卡片文字区以彩色标签呈现，并进入详情，但不作为
  声音相册的成员规则。关键词、情绪、地点、事件和人物提示按各自维度使用最新非空模型证据；一次
  重分析的空值表示没有新证据，不得静默抹除旧的正向证据，真正撤销需后续显式 tombstone 合同。
  卡片不重复标注“AI 文字”或用装饰星号声明产品的基础能力；派生内容为空时保持安静，不用格式、
  模型状态等占位文字填充。
- 卡片缩放表达信息密度而非百分比：整段声音始终完整映射到波形；卡片变宽时使用更细的
  waveform pyramid 展示分辨率，并按“概览／浏览／丰富”渐进呈现文字、时间与来源证据。
- 组件命名延续系列设计语言：`EchoButton`、`EchoIcon`……与 Shadow 的 `Shadow*` 组件对应，视觉 token 一致（Shadow/Echo 同系列）。

## 9. 里程碑

- **M0 Audio Foundation**：Qt 播放、FFmpeg decode、waveform、SQLite、immutable Original、后台 job。
  - 已完成：FFmpeg probe/流式解码、waveform pyramid、Qt 回调式播放
    （seek/pause/volume）、SQLite catalog、immutable Original、目录扫描、可恢复 job queue、
    Audio Space 列表与波形详情。
  - 已收口（2026-08-09）：waveform artifact 由 catalog 引用并复用；扫描任务身份包含文件指纹，
    同一路径变更后可重新导入；后台导入只做 Level 0，不再自动跑完整模型链；后台结果在
    已打开的 Audio Space 中可见；修复失败任务读取和桌面异步生命周期。
  - 退出标准：导入后快速可浏览、cache 可删可重建、重复扫描幂等、文件变化可重入、播放
    与 UI 不依赖推理服务在线。
- **M1 Understand**：Qwen3-ASR + forced alignment + SenseVoice，waveform ↔ transcript 双向同步。
  - 已验证（概念阶段）：本地 MLX ASR 子进程契约；`echo-cli transcribe` 的
    导入→转写→证据入库；分段时间戳；桌面端手动分析入口。
  - 已完成（正式 Runtime 切片，2026-08-09；Discovery 与声音事件迁移 2026-08-11；官方 SDK
    hard migration 2026-08-13）：Echo 以独立非管理员 App 身份消费
    `infer-runtime.consumer-core@20260813.1`／`infer-runtime.capability-catalog@20260813.1`，并由
    revision `5b2895f9f2ad4ae10ce6eaae8eacec77077d23a6` 的官方 SDK 通过 owner-only 稳定
    registration 发现本机 Consumer endpoint；后台队列提交 `audio.transcribe`，非空文字继续
    `audio.align`。四条受支持路径都读取 App-scoped Job/Attempt，并把 Core／Capability 身份、
    provider/deployment、physical model/build 与稳定错误码写入 Catalog。桌面读取层以最新对齐
    证据细化段落时间，无法可靠匹配时保留原转写时间。固定 `8787` fallback、candidate 合同分支和
    Echo 私有 Discovery／wire／header／error 实现已删除；当前旧 daemon 不参与新合同验收。
  - 默认分析策略（2026-08-09 校准）：新录音完成注册后持久入队 waveform 与
    `audio.transcribe`；应用启动时为已有但缺少 transcript 证据的在线录音做幂等回填。
    结构性扫描、导入和 waveform 优先于 ASR；ASR 失败不得影响 Original、播放或浏览。
    手动分析只作为失败重试/调试入口，不是正常产品路径。非空文字完成 `audio.align` 后，
    继续以最低队列优先级提交 `text.summarize` contextual 元数据；有效空文字会以本地-only
    `audio.detect_events` 取得事件证据。ASR 失败、未分析或空文字本身都不得反向断言“无人声”。Runtime 的
    `speech_presence` 只有完整覆盖且低于版本化阈值时才可为 `absent`。该默认仍不扩张到
    SenseVoice、diarization 或 TTS。M2 已在合格 contextual 证据之后追加独立、可重建的
    text-evidence embedding，不改变 M1 的音频分析 admission。
  - 声音事件合同（2026-08-14；官方 Catalog／SDK 已发布）：`audio.detect_events` 以
    YAMNet／AudioSet 形成有界、多标签、
    带时间区间的 `AudioEvents` 证据。Echo 以 AudioSet MID `class_id` 作为稳定身份，完整保留
    coverage、ontology、阈值／平滑 policy、模型与解码 provenance；英文 label 仅为展示文字。
    Echo 从每个稳定 class id 的最高分观察确定性派生短声音速写、关键词和事件 facet，复用现有
    声音墙、复合筛选与 text-evidence 搜索；派生展示不替代原始事件证据，也不冒充 CLAP 音频向量。
  - Contextual 展示合同（2026-08-10）：`text.summarize` 输出升级为带版本的严格 JSON，新增
    独立声音速写并保留理解摘要、关键词、情绪、地点、事件和人物提示。Echo 校验字段全集、版本、
    长度、主要书写系统和元话语；卡片不再使用正文兜底。旧 contextual job 与证据通过版本化身份
    自动进入 append-only 回填，失败只影响派生展示，不影响扫描、波形、播放和已有文字。
    v3 进一步将声音速写硬压缩到 14 个中日韩字符／7 个词，并把理解摘要改为可选压缩证据：
    短文字留空，长文字摘要必须同时满足绝对长度和相对压缩率，避免摘要与正文等长；摘要不合格
    时只降为空，不连带丢弃关键词、情绪等其他有效分析。
  - 冻结项：不再增强 Echo 内的物理模型注册、Ollama worker 或裸 Python 路由。
  - 正式 Runtime 接入边界（2026-08-09）：`audio.transcribe` 成功后读取 App-scoped
    Job snapshot，再以 `audio.align` 细化文字时间；Echo 持久化 Runtime job id、合同版本、
    provider/deployment、physical model/build、Attempt 和稳定错误码。25 MiB 上传上限在
    consumer admission 明确失败；长录音代理／切片属于后续独立 payload 切片，不允许静默
    截断原始声音。自动分析不消费 speech/TTS/voice-clone Intent；2026-09-22 的显式旁白候选
    独立接入 `speech.synthesize`，不与分析 admission 混用。
  - 长录音切片合同（2026-08-11）：当原始文件超过 Runtime 25 MiB 上限，或声音时长
    超过 10 分钟时，Echo 以原始内容身份和稳定规划版本生成 8 分钟叶子切片；该时长边界同时
    满足 `audio.detect_events` 的 600 秒直接输入上限。每次只流式
    解码一个时间窗，生成 16 kHz、单声道、16-bit PCM WAV 分析代理，按 BLAKE3 内容地址
    原子发布到可删除 cache；Original 不改写，后台不读入整个源文件或代理。切片计划、
    代理引用、每段 transcribe/align/contextual 阶段和 Runtime provenance 逐段持久化，父任务
    在任一阶段成功后都可断点续跑；整段有效空文字时，声音事件复用同一组有界代理并把每段 Runtime
    结果连同 Original 时间轴偏移聚合为一个 append-only `AudioEvents` 证据；不为同一声音并发
    占用多个本地模型候选。
  - 分层文字合同（2026-08-11）：叶子文字和对齐时间统一投影回 Original 时间轴，
    并索引为资产级文字证据；叶子声音速写再以有界子节点递归压缩，直到得到一个根速写。
    每个节点保留子区间、内容 schema 与 Runtime provenance，没有靠静默截断制造“整段摘要”。
    声音墙与轻量详情不再急切加载整份 transcript JSON，只返回有界预览和叶子计数；
    完整文字、章节与点击定位只由显式打开的单声音工作区及专用读取 owner 按需提供；
    完整文字实体的分页／虚拟化是后续大实例压测的性能门槛，不由声音墙偷偷代读。
  - 待办：SenseVoice 的窄域 emotion 能力 Intent、speaker 证据；音频合同能在
    执行中暴露 Job id 后，再补真正可中断的 Runtime 取消（当前同步 endpoint 仅在终态返回 id）。
- **M2 Library**：声音墙、声音相册、Like/评分、来源元数据筛选、自然语言搜索、人物/声音、
  时间、audio event、CLAP semantic search。
  - 首个浏览切片（2026-08-09）：声音墙成为默认首屏；资料库、横向声景卡片和详情检查器拆分
    为独立 UI owner；现有大波形页面降为展开层。用户 Like/评分持久化，卡片使用真实 waveform、
    文件时间/格式和已有 AI 文字证据；FFmpeg probe 开始保存容器、采样率、声道和嵌入标签；
    窗口 chrome 收敛为与 Shadow 同构、可拖动的单一融合标题工具栏；视图与卡片尺寸进入内容区
    顶部呈现工具栏，排序与筛选留在底栏；所选声音的 Like／评分进入右下浮动工具栏，卡片密度开始
    驱动波形分辨率与渐进信息呈现。
    网格与带胶片带的单声音视图共享筛选结果和选择身份；关键词、情绪、年份、地点与事件形成
    existing-value 复合筛选，网格末尾保留浮动工具栏安全区。
  - 首个 AI 聚合切片（2026-08-09）：contextual 证据中的关键词进入可重建的 Catalog Facet
    索引；原始模型输出仍保留在 append-only Analysis 中，Facet 只保存规范化检索键与展示值。
    关键词在卡片上提供少量代表词，并在所选声音的右侧详情中完整呈现；可重建 Facet 保留为后续
    有边界的搜索／筛选能力，不在左侧资料库中展开。不做未经证据支持的同义词或重要性推断，也不把
    关键词提升为用户确认事实。浏览投影按关键词、情绪、地点、事件和人物各维度选择最新非空证据；
    新的非空集合替换同维度旧集合，空集合不再把仍可追溯的旧正向证据从卡片和筛选中抹掉。
  - 智能相册候选切片（2026-08-09）：Catalog 将 contextual 浏览索引扩展到情绪、地点、事件和
    人物提示；相册投影只使用地点、事件、人物提示，以及 Original 的录制日期和嵌入地点，情绪明确
    保留为单段声音属性，不生成相册。候选至少需要
    两个精确成员，携带成员身份、证据维度与来源，重分析后旧成员关系自动退出；桌面只按 Catalog
    返回的成员集合浏览，不在 QML 中重新解释模型字符串。同维度新的非空证据会令旧成员关系退出；
    空值不充当否定证据。候选不是用户相册事实，不做同义词、人物
    身份或相近地点合并，用户确认／保存相册留给后续独立切片。
  - 自然语言检索首个切片（2026-08-11）：Catalog `20260811.6` 为每段声音构建有界、可重建的
    semantic document，来源由声音速写、压缩摘要、关键词、情绪、地点、事件、人物提示和有限
    文字预览组成；当前 contextual／transcript Analysis id 共同形成 source revision，任何证据
    更新都会令旧向量失效并持久入队回填。向量按精确 space 保存为 8-bit 量化投影，Runtime
    provenance 与文档一起保存；不同 space 永不混排。literal 层同时为整份有界证据建立 FTS，
    避免只有逐字文字能被精确找到。
    桌面搜索先同步返回文件名、卡片证据与 FTS 结果，320 ms 停顿后才在独立线程提交一次短暂
    query embedding；旧 generation 返回会被丢弃，Qt 主线程不等待 Runtime。混合结果把直接
    包含、FTS 与 semantic 近邻按来源排序；semantic 只披露前 40 候选中相对靠前的四分之一，
    最少 3、最多 12 条，分数只作相对排序而不显示为“置信度”。Echo CLI 提供只输出资产身份和
    相似度的诊断入口。当前只完成“AI／文字证据 ↔ 自然语言”的 provisional 检索；不声称已经
    能在没有任何文字证据时从原始波形找到火车、雨声等声音，CLAP audio↔text 双索引仍是后续
    独立能力与质量门槛。
  - 会议录音检索（2026-12-27）：在已有转写和声音描述 FTS 上增加关键词合取、有限中英会议术语、
    词前缀和索引内单字符拼写修正。字面短语优先，语义近邻独立参与。先按当前集合和筛选范围取候选，
    后台查询随输入替换。转写索引覆盖长录音全段，结果显示命中来源和文字摘录。
    选择转写命中后，只读取该录音的最新文字证据，从命中的位置回听 Original。有适用的词级对齐时，
    在长转写段内缩小试听范围，否则沿用原转写段的起点。
    校准过的文字仍可命中，试听时间只来自仍适用的时间证据。
  - 云端扩词由用户逐次确认。官方 Infer SDK 以 Echo 身份调用 cloud-only 的 `language.respond`
    和具名 Sol 6.2 部署，仅提交本次查询。最多接受四条短关键词查询，回到本地检索。
    管理端按 App 授权具名订阅部署和文本出站。授权拒绝、合同不兼容或模型不可用时继续显示本地结果。
  - 本机搜索助手在弱证据时以有限轮次生成短搜索词，在当前筛选范围查转写，逐片段核对主题和约束。
    回复必须指向本轮实际片段并引用其中的原话。Echo 核对片段里的独立线索、原字与词级对齐，
    时间和原录音路径由 Catalog 的当前转写与对齐提供。
    核查结束后保留有依据的结果，并报告未能核实的搜索。模型不可用时保留初步结果。
    首次在右侧助手栏启用时告知处理范围。官方 SDK 限制为本机回环，循环使用仅本机、禁止回退的文本路由。
    助手的候选、原话和活动只用于当前搜索。云端扩词继续逐次确认，只发送搜索框中的文字。
  - Codex 资料库协作。右侧会话经本机已登录的 Codex App Server，支持模型和推理强度选择、工具步骤
    和当前会话中的连续追问。仅启用隔离的 Echo 工具，用户明确发送的指令以及匿名匹配、状态回执进入
    Codex。转写、录音、资料名称、路径和可试听时间点都由 Echo 在本机处理并呈现。
  - 内嵌会话与显式连接的外部 Codex MCP 共享当前窗口的集合和筛选范围，以及同一组检索、聆听顺序、
    新建声音集工具。变更范围后撤销旧句柄和未采用提案。聆听与建集都由 Echo 原生界面确认，MCP
    使用带认证的本机回环连接，断开时移除属于该连接的注册。
  - 本机搜索与 Codex 共用右侧助手的范围、模式切换、输入和原话卡片。直接命中的原话沿用本机时间
    证据，可在右侧立即试听。词级对齐吻合时，原话恢复转写标点并在保全命中的句末收束。Codex 在同一
    可见范围内保留近期核实的片段，后续查空仍可回听已有原话，
    每个片段标出搜到它的词。确认和取消提案后显示 Echo 的实际状态。检索期间复用当前资料库版本的
    文字归一化结果，Codex 选择变化只更新当前身份，时钟轮询只读取变化的本机视图。
- **M3 Restore**：非破坏性 effect graph、EQ、loudness、DeepFilterNet、A/B Original。
  - 首个基础处理切片（2026-08-10）：Catalog 以 append-only revision 保存明确单位的
    `AdjustmentGraph`，当前只包含 Trim、Fade in/out 与输出 Gain；重复保存同一图保持幂等，
    Original 与缓存身份均不改变。独立“声音调整”工作区提供草稿、预览、重置和保存版本，编辑
    波形明确显示有效范围；Audio Space 的单声音视图只播放当前已保存版本，不再承载编辑控件。
    C++ audio engine 在打开播放源时把调整图预编译为帧范围与包络，在解码生产线程应用，
    Qt 实时回调继续只读取已经处理好的 SPSC buffer。当前不含导出、EQ、响度分析或降噪，
    这些必须沿同一版本图与可重建 render 边界逐项进入，不能回写源文件。
  - 首个轨道编辑交互（2026-08-10）：编辑工作区将长声音投影为可缩放、可横向滚动的时间轴，
    提供动态时间标尺、全局／选区适配、播放跟随和底部导航。裁剪边界、线性淡入淡出端点与整段
    Clip Gain dB 线都在波形轨道上直接拖动，手势期间只更新短生命周期草稿，试听时才重新准备
    播放图；支持在同一裁剪选区内切换 Adjusted／Original 做 A/B 试听。参数栏只承担精确读数、
    撤销当前草稿、清空调整与显式保存版本。此切片不伪装已实现任意包络关键帧、曲线类型、EQ、
    响度、Dynamics、降噪或导出；这些仍需先扩展 AdjustmentGraph 与执行器合同。
  - 编辑器第二个基础切片（2026-08-10）：`AdjustmentGraph` 与 Catalog `20260810.2` 将淡入、
    淡出分别扩展为 Linear、Smooth、Equal Power 三种稳定曲线；旧版本记录迁移后明确保留为
    Linear。C++ 播放生产线程按曲线计算真实振幅，时间轴绘制与试听执行共享同一枚举合同，不再把
    曲线当作纯 UI 外观。编辑工作区增加短生命周期时间选区、选区循环、按选区裁切，以及按完整
    手势合并的 Undo／Redo；`SoundAdjustmentDraft` 独立承担校验、历史和显式发布，时间轴与右侧
    精调检查器只负责直接操作和呈现。此切片仍不包含关键帧包络、响度测量、EQ、Dynamics、降噪
    或导出；这些应各自以真实执行器和可验证用户结果进入后续版本图，而不是先放置无效控件。
  - 编辑器第三个基础切片（2026-08-10）：`AdjustmentGraph` 与 Catalog `20260810.3` 增加可旁路的
    20–240 Hz Low Cut 参数；二阶 Butterworth 高通在 C++ 解码生产线程按声道维护状态并作用于
    真实试听，Seek 会重置滤波器状态，Qt 实时回调仍只消费已处理 PCM。编辑器底部精调台提供开关、
    频率滑块、完整 Undo／Redo、显式保存版本与 Original A/B；Audio Space 播放当前已保存参数。
    此切片不把 Low Cut 扩张为尚未实现的参数均衡器，也不包含响度、Dynamics、降噪或导出。
  - 首个高级恢复切片（2026-08-10）：`AdjustmentGraph` 与 Catalog `20260810.4` 增加固定频段的
    三段均衡增益（120 Hz 低频搁架、1 kHz 中频峰值、8 kHz 高频搁架，均为 ±12 dB）；Catalog
    继续 append-only 保存 authored centibel intent，滤波系数与逐声道状态只由 C++ 播放计划准备。
    三段 Biquad 在解码生产线程执行，Seek 会重置状态，实时回调仍只读取已处理 PCM。调整工作台
    将窄纵向基础面板与独立三段均衡面板并排，恢复正常可读字号并降低默认波形高度，为后续真实的
    响度、Dynamics 与降噪 panel owner 留出空间；未实现能力不显示空控件。
  - 三段均衡试听连续性修正（2026-08-10）：播放中的 EQ 手势不再销毁并重建解码会话；QML 以
    16 ms 合并窗口发布最新目标，C++ 播放会话通过原子参数邮箱交给解码生产线程，并在两个完整
    Biquad 状态组之间做 30 ms 线性交叉过渡。预处理 ring 收敛为约 85 ms，保证回调仍只读取已
    处理 PCM，同时避免两秒旧声音掩盖交互结果。设备输出前增加不属于 authored graph 的安全
    保护 owner：短攻击／释放包络配合可微软上限，替代 `[-1, 1]` 硬截幅；Seek 同时重置滤波和
    保护状态。此修正不改变 Catalog schema，也不把安全保护冒充为可编辑 Dynamics／Limiter。
  - 首个 Dynamics 切片（2026-08-10）：`AdjustmentGraph` 与 Catalog `20260810.5` 增加可旁路的
    立体声联动软拐点压缩器，稳定保存 Threshold、Ratio、Attack、Release 与 Makeup authored
    intent。C++ 独立 `DynamicsProcessor` 在三段均衡和 Clip Gain 之后、淡入淡出包络与设备安全
    保护之前执行；跨解码块保留检测包络，Seek 重置状态，实时参数变更只更新最新目标而不重启
    播放。调整工作台新增紧凑 Dynamics 面板与真实传递曲线，所有控制进入同一草稿历史、Original
    A/B、显式保存和 Audio Space 已保存版本播放合同。此切片是峰值压缩，不宣称已经具备 LUFS
    响度测量、自动增益、Limiter authored effect、多段压缩或降噪。
  - 播放响度反馈切片（2026-08-10）：独立 `LoudnessMeter` 在设备安全保护之后读取实际 prepared
    PCM，以 BS.1770 K-weighting 和精确 400 ms 滚动窗口计算 Momentary LUFS，同时发布带衰减保持的
    Sample Peak 与压缩器实时 Gain Reduction。测量在解码生产线程执行，Qt 回调仍只复制 ring 中
    PCM；播放会话经原子快照把三个只读指标交给桌面控制器，Dynamics 面板以紧凑电平条和数值反馈
    当前听到的处理结果。Seek 会重置测量窗口。此切片不改变 `AdjustmentGraph` 或 Catalog schema，
    也不把 Momentary LUFS／Sample Peak 描述成整段 Integrated LUFS、True Peak 或响度归一化结果。
  - 总输出与整段分析切片（2026-08-10）：`AdjustmentGraph` 与 Catalog `20260810.6` 增加可旁路的
    最终输出限制器，稳定保存 Ceiling 与 Release；独立 `OutputLimiter` 在淡入淡出之后、设备安全
    保护之前，以 64 帧子块预读和四相重建峰值估计驱动立体声联动增益，支持播放中 latest-wins
    参数更新、Seek 重置与实时衰减反馈。实时表与整段分析共同消费抽出的 `KWeightingFilter`，避免
    出现两套响度定义；独立后台控制器快速遍历当前调整后的完整预览，以 400 ms／100 ms 分块及
    BS.1770 绝对／相对门限计算 Integrated LUFS，并给出 4× 重建 True Peak 估计，过程中不占用
    音频设备、不阻塞 Qt 主线程。总输出面板把限制器控制、实时衰减和显式“分析”结果收在同一
    区域；结果以完整调整身份防止旧结果冒充当前草稿。本切片尚不提供响度自动归一化、标准合规
    报告、导出渲染或持久化分析缓存，True Peak 明确是预览估计而非交付认证。
  - 目标响度建议切片（2026-08-11）：独立 `LoudnessGainAdvisor` 把当前完整预览的 Integrated
    LUFS、真峰值估计、用户选择的目标与总输出 Ceiling 投影为 0.1 dB 步进的透明 Clip Gain
    建议；正增益同时受实测真峰值余量与 authored Clip Gain 范围约束，不依靠下游 Limiter
    隐式制造响度。总输出面板提供 -23／-18／-16／-14 LUFS 快速目标，明确展示建议增益、预计
    响度以及峰值或参数范围限制；用户显式“应用”才把结果写入当前草稿，并形成一条可撤销历史，
    调整身份变化后旧分析立即失效并要求重算。目标选择只是工作区暂态，不冒充平台标准、持久化
    调整或已经完成的归一化；本切片仍不包含自动批处理、导出渲染与交付合规认证。
  - 参数均衡切片（2026-08-11）：Catalog `20260811.1` 将原固定三段增益无损提升为六段参数
    均衡 authored intent；每段明确保存启用状态、Bell／Low Shelf／High Shelf／Notch 类型、
    20 Hz–20 kHz 频率、0.10–20.00 Q 与 ±12 dB 增益。旧 120 Hz／1 kHz／8 kHz 调整迁移到
    等价节点，原 revision 与 Original 均不改写。C++ `ParametricEqualizer` 成为唯一执行器，六段
    Biquad 与快速连续编辑继续在完整状态组之间做 30 ms 交叉过渡；播放中通过生产线程控制邮箱
    更新，不进入 Qt 实时回调。编辑面板以同一 C++ 系数计算真实响应曲线，提供六个可直接拖动的
    节点及所选频段的类型、频率、Q、增益精调，所有操作进入同一草稿历史、A/B、保存与整段响度
    分析合同。本切片不伪造实时频谱，也不包含动态 EQ、线性相位、卷积混响或第三方插件宿主。
  - 首个离线导出切片（2026-08-11）：独立 `OfflineWavRenderer` 复用试听的完整 authored
    adjustment 执行顺序，但明确排除只用于设备试听安全的 `OutputGuard`；渲染以固定内存流式
    输出 48 kHz、双声道、24-bit PCM WAV，并对最终量化样本重新计算 Integrated LUFS 与 True
    Peak 估计。Qt `RenderExportController` 在后台执行、节流发布进度、支持协作取消，并通过
    `QSaveFile` 原子提交，禁止目标覆盖 immutable Original。Catalog `20260811.3` 新增用户交付
    文件的 publication provenance：源 Asset、最新已保存 adjustment revision、规范化输出路径、
    格式、帧数、大小、BLAKE3 内容身份与响度证据；它与可清理／可重建的 cache artifact 分离。
    编辑器顶部提供专用导出入口与本地文件选择，草稿未保存时拒绝导出，保证结果可追溯；旧
    `20260811.1`／`.2` Catalog 均可连续原子迁移。本切片尚不包含 RF64、其他编码格式、批量
    导出、响度合规报告、交付队列恢复或文件历史管理界面。
  - 批量交付与格式管理切片（2026-08-11）：声音墙可把当前筛选结果作为一个有界批次交付，
    不要求逐条进入编辑器。批次逐条复用每段声音已保存的 adjustment revision，支持 WAV
    16-bit PCM、WAV 24-bit PCM 与 FLAC 24-bit lossless 三个明确 profile，统一输出为 48 kHz
    stereo；文件名以声音速写／嵌入标题／原文件名依次取首个可用 stem，并以 `-2`、`-3` 保留
    同名结果，永不静默覆盖 Original 或已有交付文件。批次状态与每条输入快照原子保存在 Echo
    应用状态目录；异常退出后运行中条目退回待处理并可继续，取消只停止未完成条目，单条失败不
    终止其余任务。每个成功文件仍逐条进入 Catalog publication provenance，格式、位深、内容
    身份、大小和响度证据与单条导出一致；恢复清单不是用户交付历史的第二事实来源。此切片不
    声称具备 RF64/BWF、采样率转换选项、响度合规报告、多声道交付或格式预设编辑器。
  - 首个修复链切片（2026-08-11）：`AdjustmentGraph` 与 Catalog `20260811.7` 增加可旁路的
    自适应宽带降噪与去齿音 authored intent。宽带降噪以立体声联动的电平与噪声底跟踪，只在
    低电平背景区间做软拐点向下扩展；参数与增益均以有界时间常数连续过渡，避免拖动、旁路和
    跨解码块产生点击或“滋滋”破音。去齿音以可调高频侧链检测驱动高频分量衰减，保留低频与
    主体语音；两者都位于 Low Cut 之后、参数均衡与 Dynamics 之前，并进入同一草稿历史、
    Original A/B、保存版本、整段响度分析及离线导出合同。独立 Restoration 面板只显示真实
    可试听控件，并明确首版宽带降噪擅长稳定底噪与停顿区间，不冒充能消除语音下噪声的神经
    修复；DeepFilterNet、去混响、源分离和 AI restoration 仍通过后续 InferenceBackend Intent
    进入，不塞入实时回调或 Catalog。
  - 可编排效果链切片（2026-08-11）：`AdjustmentGraph` 与 Catalog `20260811.9` 将修复、参数
    均衡、Dynamics、算法空间和总输出提升为一条有界的 authored effect chain。首版每种节点只
    允许一个实例，以稳定类型承担身份；修复、均衡、Dynamics 与空间可重排并可整节点独立旁路，
    总输出固定为链尾，Low Cut、片段增益与淡化仍是片段层处理，不伪装成可任意移动的效果节点。
    旧 revision 迁移为“修复 → 均衡 → Dynamics → 空间 → 总输出”，因此默认试听和离线导出保持
    既有顺序。C++ 播放计划按同一持久链执行，编辑器以纵向节点链选择面板、显示旁路状态并约束
    重排；所有节点参数继续进入统一草稿历史、Original A/B、响度分析、保存版本和离线导出合同。
    首版不引入没有真实消费者的多实例 UUID、分支／并行图、发送总线、第三方插件宿主或自动化
    包络；Delay 等可重复效果要等其真实执行器与清晰交互一同进入再扩展身份模型。
  - 长链编辑布局切片（2026-08-11）：声音调整继续使用“时间轨道在上、调整工作台在下”的可拖动
    纵向分割；下层收敛为“信号链在左、当前节点参数在右”的可拖动横向分割，不再让基础调整、链
    导航和参数页作为三个固定宽度栏争夺空间。片段／前级固定在信号链入口，总输出固定在链尾，只有
    中间 authored insert 节点独立滚动，因此长链仍保持入口、顺序、旁路和母线可见。裁切、淡化、
    Low Cut 与 Clip Gain 仍属于不可重排的片段层处理；此布局不引入分支图、并行路由或新的 DSP
    语义，后续只有出现真实发送／总线消费者时才增加可选节点图视图。
  - 可编辑效果目录切片（2026-08-11）：Catalog `20260811.10` 允许用户从当前有界恢复链中删除
    或重新加入修复、参数均衡、Dynamics 与算法空间单实例节点；节点仍可排序和整节点旁路，
    总输出始终存在并固定在末端。删除只改变 authored topology，不销毁该节点保留的参数；重新加入
    时沿用参数并显式启用，所有增删、排序与旁路继续进入同一草稿历史、保存版本、试听、响度分析
    与离线导出合同。效果目录只列出已有真实执行器的恢复性节点，不借“插件”外观承诺多实例、
    分支、发送总线、第三方宿主或创作型效果。C++ 执行计划以固定容量和 active count 表达可选拓扑，
    实时回调不分配；片段增益改为明确的 pre-chain 固定阶段，不再错误附着在可删除的 EQ 节点上。
    同期独立验证 DeHum 与 DeClick 两个恢复型 DSP owner；DeHum 尚待 authored 参数接入，DeClick
    还需要播放与离线渲染共享的固定延迟补偿，因此二者本切片只进入构建和算法测试，不提前显示
    无法形成试听／导出闭环的控件。
  - 延迟感知修复组件切片（2026-08-11）：Catalog `20260811.11` 在保留既有节点 wire identity
    的前提下追加 DeHum 与 DeClick 两个有界单实例修复节点。旧声音和新建默认图都不自动加入它们，
    因此迁移不改变既有试听；用户从效果目录显式加入后，DeHum 保存 50／60 Hz、谐波数、Q 与有限
    抑制度，DeClick 保存灵敏度、最大短脉冲宽度和修复混合，并各自支持删除、重排和整节点旁路。
    C++ 将链顺序、处理器生命周期、参数更新、重置和固有延迟收拢为独立 prepared effect-bus
    owner；DeClick 在 48 kHz 下固定 97 帧前视延迟，节点存在期间即使旁路也保持该延迟，避免开关
    引起时间跳变。播放、Seek、整段分析和离线导出统一丢弃链首延迟并以零输入补足链尾，最终帧数、
    时间位置、Trim 与 Fade 均继续锚定 Original 时间轴。延迟只在解码生产线程／离线渲染路径中
    补偿，Qt 实时回调仍只复制已经补偿的 PCM；本切片不引入多实例、分支、发送、插件宿主或允许
    改变延迟的实时拓扑编辑。
  - 可复用处理方案切片（2026-08-11）：Echo 将一组可复制的恢复性参数从某段声音的完整
    `AdjustmentGraph` 中明确抽为具名“处理方案”。处理方案拥有稳定 identity，内容以 immutable
    revision append-only 保存；应用时把所选 Low Cut、修复、DeHum、DeClick、参数均衡、Dynamics、
    算法空间与总输出意图确定性物化为目标声音自己的新 adjustment revision，目标声音原有 Trim、
    Fade 与片段 Gain 永远保留。默认“合并”只覆盖方案声明的处理组件；显式“替换处理链”也只替换
    处理域，不越过片段边界。单段与批量应用共同保存方案 revision、合并方式以及逐目标
    updated／unchanged／failed 收据，使一次应用可审计且不会把部分失败冒充整体成功。
    共享方案只存在于 Rust Catalog／应用层；C++ 实时与离线执行器继续只编译每段声音已经物化的
    本地 `AdjustmentGraph`，播放回调绝不查询方案库。首版没有 live-link、自动传播、任意节点图、
    多实例 UUID、参数智能适配或跨声音共享分析测量；复制后每段声音独立演进，后续更新必须由用户
    再次显式应用。
  - 处理方案管理与安全回退切片（2026-08-11）：具名处理方案继续使用稳定 identity，用户可修改
    名称、从一段声音的已保存调整显式追加新的 immutable revision，并把不再使用的方案归档；归档
    只令方案退出选择与应用入口，不删除历史 revision 或既有批次收据。声音墙增加独立于当前检查器
    主选项的多选集合，普通点击建立单选，Command 点击切换成员，Shift 点击按当前结果顺序连续选择；
    顶部方案入口仍明确作用于“当前结果”，多选浮动操作只作用于所选声音，避免一个按钮在不同选择
    数量下静默改变语义。
    每次方案应用完成后允许一次显式批次回退：只有目标声音当前 adjustment revision 仍等于该批次
    物化出的 revision 时，才把批次前的图（或从未调整时的 identity graph）追加为新的本地 revision；
    后续又被编辑、再次应用或删除的目标以 conflict／failed 逐项记录，绝不覆盖更新的用户工作。
    回退本身也持久保存批次 identity、时间和逐目标 restored／unchanged／conflict／failed 收据，数据库
    错误仍回滚整个事务。此切片不提供 redo、跨设备同步、live-link 自动传播、批量参数自适应或把
    方案 revision 直接作为播放图；所有试听、分析与导出继续只读取每段声音自己的最新调整版本。
  - 持久处理历史切片（2026-08-11）：桌面端把既有方案应用批次与一次性回退收据投影为独立的
    “处理历史”，按批次创建时间倒序显示方案当前名称、实际使用的 immutable revision、合并方式、
    目标数量以及 updated／unchanged／failed 结果；方案后来改名或归档都不删除历史，审计 identity
    仍以 recipe／revision／batch 为准。未产生回退收据的批次可从历史中再次发起同一安全回退；一旦
    回退完成，历史永久显示 restored／unchanged／conflict／failed 汇总，不提供 redo，也不把冲突
    伪装成成功。此投影直接聚合已有持久表，不复制声音参数、不修改实时链，并以有界最近记录避免
    桌面一次加载无界审计数据；逐声音诊断与跨设备历史同步留待后续切片。
  - 源锚定片段编排与效果遮罩切片（2026-08-11）：Echo 在 immutable Original 与既有恢复链之间
    增加一层有界、可逆的片段编排。分割只建立原音频时间边界；“隐藏”保留来源区间和恢复入口，
    但不进入结果时间；“静音”保留原时长并输出零信号；“插入空隙”只生成无来源静音，不把外部素材
    拼接伪装成轻量修整。每个来源片段可保存自己的增益与淡化，非连续区间连接由执行计划添加短暂
    平滑边缘，Original 本身永不改写。旧 adjustment revision 确定性投影为覆盖既有 Trim 的单一可听
    来源片段，因此迁移不改变试听或导出。
    效果遮罩始终锚定 Original 时间而不是会收拢的结果时间；一个遮罩可选择多个已有 insert 节点，
    多个遮罩重叠时仍按 authored effect chain 的串行顺序组合。某节点首次进入遮罩后只在其全部遮罩
    并集内生效，未进入遮罩的节点继续整段生效；边缘以有界 feather 做 dry／wet 平滑，处理器状态仍
    连续推进，避免遮罩开关产生点击。首版继续复用每种效果的一套参数与单实例 identity，不引入局部
    参数副本、分支图、发送总线或外部素材组合；Master 与带固有前视延迟的 DeClick 暂不接受局部
    遮罩。试听、整段分析与离线导出必须消费同一个 prepared source-edit／mask plan，并严格保持
    隐藏、静音、空隙、片段增益和局部效果的帧数及边界一致。
  - 单轨专业操作补齐切片（2026-08-30）：Echo 借用成熟波形编辑器的区域操作语法，但仍保持
    Library-first 的单资产非破坏性边界。时间选区可用 `S` 建立区域边界，`Delete` 以可恢复的隐藏
    语义闭合所选时间，`M` 保留时长静音，`R` 恢复来源；播放头无选区时也可用 `S` 精确分割。
    一个完整来源区域可打开独立检查器，原位精调区域增益、淡入／淡出时长和 Linear／Smooth／
    Equal Power 曲线；区域带直接绘制同一 authored envelope，草稿 Undo／Redo、试听、整段分析与
    离线导出继续消费既有 `EditSegment`／`SourceEditPlan` 合同，不复制另一套波形处理实现。
    Scene、Delay、Modulation、Digital Degrade、Tape、Auto-Wah 与 Stereo 等输入驱动 Creative
    节点可从当前时间选区直接建立 Original-time effect mask；Master、DeClick、Transform、Drive、
    Rotary、Freeze、Granular、Pitch 与 Beat Repeat 因终端或完整历史／固定延迟要求，在 Domain、
    C++ 执行计划和桌面投影中统一拒绝局部遮罩。此切片不把 Echo 扩张为多轨 DAW：外部素材拼接、
    region 移动／复制粘贴、交叉淡化、自动化关键帧、录音编排、发送总线和第三方插件宿主仍不在
    当前单轨修复工作区的产品合同内。
  - 爆破音修复切片（2026-08-11）：`AdjustmentGraph` 与 Catalog `20260811.15` 在既有
    Restoration 节点内增加默认旁路的 De-plosive authored intent，稳定保存低频边界、灵敏度、
    最大抑制度与释放时间；它在宽带降噪和 De-esser 之前处理话筒近讲产生的短促低频爆发，继续随
    Restoration 节点参与重排和 Original 时间遮罩，不增加新的链拓扑 identity。独立 C++ owner
    以立体声联动的快／慢低频包络和宽带占比识别瞬态，只衰减分离出的低频分量；参数、启停和旁路
    都逐样本平滑，所有工作区在构造时分配，算法零前视、零固有延迟。试听、实时参数更新、整段
    分析与离线导出继续复用同一 effect-chain 执行器；离线 24-bit 结果与关闭设备保护后的试听 PCM
    有量化误差内的一致性回归。同期移除 De-esser 的块内临时分配，Qt 音频回调仍只复制已处理
    ring buffer。本切片不冒充去风噪、去混响、神经修复或任意多实例插件，也不改变声音空间、卡片、
    全局颜色和图标体系。
  - 声道修复切片（2026-08-11）：`AdjustmentGraph` 与 Catalog `20260811.16` 追加默认不进入
    authored chain 的单实例 Channel Repair 节点，保存左右极性反转、声道交换、单声道折叠与
    `-100..100` 平衡意图；旧 revision、默认声音和既有处理方案迁移后保持原试听。独立 C++ owner
    将所有参数合成为 `2×2` 声道矩阵，按“极性 → 交换 → 无增益平衡 → 双声道居中单声道”顺序
    执行，并以 20 ms 逐样本过渡处理参数、启停与旁路，实时线程不分配。节点进入统一草稿历史、
    效果目录、遮罩、处理方案、实时播放、整段分析和离线导出；首版不把立体声宽度、空间化、
    相位旋转或创作型声像自动化混入恢复工具。
  - 算法空间角色数据面切片（2026-08-12）：Catalog `20260812.1` 在既有单实例 Space 节点中
    追加稳定的 Room／Hall／Plate authored character；旧 revision 缺字段时确定性恢复为 Room，
    迁移只前移 schema identity，不重写历史 JSON 或 Original。Room 冻结既有四延迟算法与数值
    行为，Hall／Plate 由独立 `DiffuseSpaceReverb` owner 以双声道输入扩散、八路 Householder FDN、
    RT60 反馈和湿声带通形成两套真实拓扑调音；实现为 Echo clean-room 代码，不复制或链接
    JUCE／Dragonfly／DaisySP ReverbSc／Soundpipe RevSC。构造阶段一次性分配，逐帧路径零分配，
    character 或其他参数变化继续在完整引擎间做 50 ms 过渡；三者报告零处理延迟，Pre-delay 与
    湿声首达只属于效果内容，不进入 DeClick 时间线补偿。Catalog、桌面只读投影、轻量播放、
    实时试听、整段分析及单次／批量离线导出共用同一 character；桌面保存入口现已显式携带并验证
    character，草稿变更可沿统一发布合同写入 Catalog。Space 面板以 Room／Hall／Plate 三段选择器
    调用同一 draft setter，选择进入 Undo／Redo、dirty、保存和重载；面板与信号链标题共享统一几何。
    Spring
    必须由色散／模态独立 owner 实现，卷积与 IR 资产许可、哈希和延迟合同也另立里程碑，二者都
    不伪装成 FDN preset 或 Restoration。
  - 首个 Creative VFX 数据与执行切片（2026-08-12）：Catalog `20260812.2` 将场景滤镜、延迟、
    调制与角色化变声保存为四个稳定、可独立旁路的 authored singleton 节点；旧 revision 迁移后
    四者全部关闭，既有链顺序、听感与 Original 均不改变。场景覆盖 Telephone／Radio／Intercom／
    Behind Wall／Underwater，延迟覆盖 Slapback／Echo，调制覆盖 Chorus／Flanger／Phaser／Tremolo，
    角色化覆盖 Robot／Monster／Tiny／Giant／Ghost；最后一族明确是夸张听感而非身份克隆或自然
    换声。每个家族都有独立 DSP owner、类型化参数与无点击更新；构造时完成有界缓冲分配，实时
    process/update 不分配，静音不生声。Scene、Delay、Modulation 报告零基础设施延迟；Transform
    固定 50 ms 并与 DeClick 一同由共享 effect-chain 做顺序无关的时间线补偿，固定延迟节点不接受
    Original 时间遮罩。试听、整段分析、单次／批量离线导出和处理方案都消费同一执行合同；桌面
    投影提供完整 Creative map 与 live update 入口，通用工作台以四个独立 Creative 节点接入效果
    目录、排序、旁路、草稿历史、处理方案和专属参数页，并保持一次家族调参只生成一个 Undo 手势；
    Original 试听只旁路 Creative，不丢弃已选角色和参数。本切片为 Echo clean-room 实现，不引入 JUCE／Dragonfly／
    DaisySP ReverbSc／Soundpipe RevSC／Signalsmith Stretch，也不进入 Restoration、AI 或 Runtime。
  - 确定性空间与数字劣化切片（2026-08-12）：Catalog `20260812.4` 在 Listening continuity
    `20260812.3` 之后为既有单实例 Space
    character 追加稳定 wire 值 `3` 的 Spring；它不复用 Hall／Plate FDN，而由独立
    `SpringSpaceReverb` 以三路色散波导、稳定全通
    节、回程高频损耗与正交双声道编解码形成真实弹簧听感。它复用 Space 的 Mix／Pre-delay／Decay／
    Size／Damping／wet cuts 意图，报告零基础设施延迟，传播时间只属于湿声内容；构造时准备固定
    工作区，实时 process／update 不分配，结构变化以完整状态交叉过渡。Creative JSON 同时追加
    默认关闭的独立 Digital Degrade singleton：Bitcrusher、Sample-rate reduction 与显式同时消费
    两组 typed settings 的 Lo-Fi；处理仅由输入驱动，不加 dither、hiss 或其他独立声源，报告零
    基础设施延迟并支持 Original 时间遮罩。旧 Catalog revision 缺少新 Creative 字段时确定性恢复
    为 disabled，既有 Room／Hall／Plate wire、旧 Creative 听感、链 active count 与 Original 均不变；
    试听实时更新、共享 effect-chain、整段分析、离线导出与处理方案使用同一合同，专属控件由 UI
    owner 接入。卷积由下一独立确定性里程碑先交付 owned source store、BLAKE3 source／prepared
    identity、append-only IR provenance／license、离线 48 kHz preparation、可验证的无分配 runtime
    bank 与明确失败语义；不得只增加一个 IR 路径控件，也不得把 2ch dual-mono 宣称为 true-stereo。
    Freeze／Granular 因静音后持续生成内容和尾音边界不同，不纳入本输入驱动切片。
  - 卷积空间底层资产与执行切片（2026-08-13）：新增独立 `echo-ir` 生命周期 owner，将 exact source
    WAV 以 BLAKE3 内容地址保存到不可逐出的 durable store；同一 source 只存一份，每次导入仍追加
    独立的标题、作者、出处与用户声明 license 记录。发布顺序固定为 source object → canonical
    preparation cache → provenance event，失败最多留下可延后 GC 的孤儿对象，不留下指向缺失 source
    的记录。离线 preparer 仅接受 classic RIFF/WAVE 的 PCM16／24／32 或 float32、mono／stereo、
    8--192 kHz，以及声道掩码明确的常见 WAVE_FORMAT_EXTENSIBLE；RF64、压缩 WAV、歧义 layout、
    non-finite、数字静音、超过五秒或超过 32 MiB 的输入 fail closed。结果保留幅度、前导静音和
    accepted tail，以带 preparation／avcodec／swresample identity 的 portable header 与 planar
    float32@48 kHz 写入可重建 cache；cache 删除后可从 owned source 重建为相同 prepared hash。
    runtime 使用固定 pin 的 MIT `FFTConvolver` core 与 MIT Signalsmith FFT adapter，未复制其
    Ooura-derived AudioFFT；构造阶段完成分区 FFT 与全部分配，process／update／reset 零分配、
    零锁、零基础设施延迟。v1 支持 mono IR 驱动 L／R 或 2ch stereo-parallel L→L／R→R，明确不称
    true-stereo；稳定旁路停止 FFT 并清空 history，重新启用从空 bank 淡入。Catalog `20260813.2`
    保存 immutable import identity、source／prepared hash、append-only rights/provenance 与 authored
    Algorithmic／Convolution Space mode；桌面以异步本地 WAV 导入完成 source → preparation → provenance
    闭环，用户必须显式声明 SPDX 或“本人拥有且不再分发”，失败只展示有界错误而不发布半成品。
    worker 构造并验证完整 ready bank，音频块边界发布；IR identity 切换显式采用旧 wet fade-out →
    history reset → 新 wet fade-in，不假称保留切换前卷积历史。实时播放、整段响度分析、单次与批量
    离线导出消费同一 Space 参数和 validated artifact，导出仍沿用 authored frame count 并截断尾音。
    true-stereo、云端 IR 浏览、bundled 第三方 IR 与 include-effect-tail 均不在本切片。
  - 驱动与旋转扬声器切片（2026-08-13）：Catalog `20260813.1` 在 Creative map 与 authored
    chain 尾部追加默认关闭的 Drive 和 Rotary 两个独立 singleton。Drive 提供 Soft Clip／
    Overdrive／Fuzz、干湿比、驱动量、音色与输出增益；独立处理器以二倍过采样和固定 FIR 抑制
    非线性混叠，并始终报告 32 帧基础设施延迟，使启停、旁路和链内重排不会跳时。Rotary 提供
    Slow／Fast／Brake、干湿比、运动量与立体声宽度；独立处理器以低／高频分路、两组受约束转速、
    幅度调制和有界分数延迟形成通用旋转运动，不冒充任何品牌箱体，基础设施延迟为零。两者都在
    构造期准备工作区，实时 update／process 不分配，静音不生声；首版因 Drive 固有延迟和 Rotary
    的连续运动状态均不接受 Original 时间遮罩。试听、整段分析、离线导出、Catalog revision、
    处理方案与专属 Creative 参数页共享同一类型化设置；旧 `20260812.4` revision、Listening 状态、
    Creative JSON 和 effect-chain bytes 在迁移时不改写，缺失字段只在读取时恢复为 disabled 默认值。
  - 冻结／颗粒与真立体声空间切片（2026-08-14）：Catalog `20260813.4` 为 Creative chain
    追加默认关闭的 Freeze 与 Granular。Freeze 保存源时间锚定的频谱捕获点和干湿比，并由执行层
    预读固定历史；Granular 保存颗粒大小、密度、回看、散布、音高、声像与确定性种子，使试听与
    导出可重复。两者均是明确创意处理，不生成新的来源材料；由于各自依赖完整源历史，首版不接受
    局部效果遮罩。Catalog `20260813.5` 同时把 convolution IR preparation 明确分为 mono、
    stereo-parallel 与 `LL/LR/RL/RR` true-stereo：用户导入四声道 WAV 时必须显式选择后者，
    Echo 从不依通道数猜测布局。v2 true-stereo 以四条卷积路径实现 `wetL=LL(L)+RL(R)`、
    `wetR=LR(L)+RR(R)`；既有 mono/stereo IR 仍保持原路由与字节身份。Creative 目录、草稿
    历史、处理方案、实时试听与离线导出已消费 Freeze／Granular；Space 的导入界面会显示 IR
    实际布局与来源／许可证据。此切片不包含云端 IR 浏览、捆绑第三方 IR、生成式环境声，或效果尾音
    超出 authored 声音时长的导出。
  - 输入驱动 Creative VFX 扩展（2026-08-15）：Creative chain 追加默认关闭的 Tape、Pitch 与
    Auto-Wah 三个独立 singleton。Tape 只以既有输入产生饱和、wow/flutter 与衰减式 dropout，不添加
    独立噪声源；Pitch 提供固定因果延迟的移调、可选和声与明确标为 spectral colour 的 formant colour，
    不作特定人声身份保持或模仿声明；Auto-Wah 是包络跟随共振滤波。三者都拥有类型化 JSON、处理方案、
    Runtime／离线执行、桌面目录、草稿历史和中文面板；旧 revision 缺失字段恢复为 disabled defaults。
    Pitch 因固定延迟不能使用局部 effect mask，Tape 与 Auto-Wah 可遵循普通可遮罩 insert 语义。
  - 立体声、节拍重复与本地 Creative 快照（2026-08-15）：Creative chain 追加默认关闭的 Stereo
    与 Beat Repeat 两个独立 singleton。Stereo 是零延迟的 mid/side 宽度和等功率声像处理，不把单声道
    信号伪装成立体声；Beat Repeat 使用预分配的源历史、30–500 ms 切片、1–4 次重复与可选反向读出，
    固定报告最多两秒的因果延迟，因此不能使用局部 effect mask。两者的类型化 JSON、处理方案、实时
    试听、整段分析、离线导出与桌面面板使用同一范围约束，旧 revision 缺失字段恢复为 disabled defaults。
    Creative 页还可将一个已验证的 Creative 参数快照与 authored effect chain 保存为最多 32 个本地命名
    预设；它们只保存在应用设置中，应用时仍是当前声音的一次可撤销调整，不创建通用预设系统、不写回
    Original，也不保存生成式来源。
  - Creative 场景与 Delay Ducking（2026-08-15）：Creative 页提供 Voice memo、Night drive 与
    Dream voice 三个可撤销的参数宏；它们只应用既有确定性 VFX 参数与节点，不保存 `preset_id`，
    不创建生成式声源。Delay VFX 增加默认关闭的输入包络 Ducking，使用被处理源自身的响度按
    Amount／Attack／Release 降低湿声，既不接收外部 sidechain，也不改变 Echo feedback；类型化
    JSON、实时试听、离线导出和桌面面板共享同一范围约束。Reverb 仍通过旧固定参数保存通道，
    因此没有在本切片暴露半持久化的 Ducking 控件，留待专门的契约迁移。
  - Reverb Ducking 契约迁移（2026-08-15）：算法 Space 的 Reverb 现以同一输入包络语义提供
    默认关闭的 Ducking；Amount／Attack／Release 只缩放输出中的湿声贡献，不改变 Room、Hall、
    Plate 或 Spring 的内部反馈。领域设置、Catalog JSON、桌面 ABI、播放／导出投影与 Space 面板
    都保留同一组有界字段；旧 revision 缺失字段恢复为 disabled 默认值。桌面继续使用已有的原子
    Space 参数 map 承载该算法空间专属控件，而不是延长历史固定参数信号。
  - 频谱修复工作区 P0（2026-08-15）：Echo 从 immutable Original 解码为 canonical 48 kHz mono，
    用 `2048` 帧 Hann STFT／`512` 帧 hop 生成最多 `1024×128` 的有界频谱概览；概览以版本化 JSON
    payload 写入 content-addressed cache，Catalog 仅保存可重建的 derived-artifact reference，损坏或
    schema 不兼容时隔离并重建。桌面通过单一 Rust/CXX/Qt 投影消费该概览，在编辑工作区显示与时间轴
    同一 viewport、选区和播放头的 Original 只读频谱图。领域层定义 source-time + Hz + attenuation
    + feather 的至多 64 个参数区域；桌面草稿、Undo/Redo、Catalog JSON 与原生投影完整传递这些语义，
    频谱图上的拖拽新增一个可清除的默认柔和衰减区域。P1 的 `2048/512` Hann STFT 核既提供独立离线
    处理，也提供跨解码块保持重叠历史、seek 时重置、结束时只补齐真实源时长的 producer-thread stream；
    它在 `SourceEditPlan` 之前进入共享 `PlaybackSession`，因此实时试听、离线 WAV/FLAC 导出和响度分析
    使用同一 source-anchored 语义。合成正弦覆盖区域内衰减、区域外保持、任意分块和尾部时长；离线导出
    契约覆盖真实消费链。画笔、修补、细粒度选择编辑和更丰富的区域参数面板仍须作为后续单独契约完成，
    不得把显示 cache 或像素坐标伪装成用户修复事实。
  - 频谱工作层 P2（组合合同，待实现）：需要“擦除／克隆／修补”等破坏性频谱工具时，用户必须先显式
    创建一个资产唯一的 `SpectralWorkingLayer`；它不是每笔操作新建的 Adjustment，也不是可写 Original。
    它只可锚定 immutable Original 的内容 identity，故可听结果的首版顺序固定为
    `Original → SpectralWorkingLayer → 既有非破坏性调整／SourceEditPlan → Output`。这使均衡、修复、
    动态、空间、Creative VFX、母带及时间编辑全都位于工作层之后：它们仍可独立修改、旁路或重排，不会因
    已有破坏性频谱笔刷而要求用户重置、冻结或拆分前置调整。工作层内部可连续进行破坏性笔刷与修补，并在
    局部 copy-on-write 时频 tile 上合并；产品默认只把它呈现为一个可旁路、可整体移除、可保存版本的层，
    不以每一笔污染信号链。它保存 Original content identity、tile manifest、工具／算法版本和必要的笔画
    证据；预览／完整 render 是可删除的 derived cache，不能反过来成为编辑事实。AI／非确定性修补始终先
    产出 Candidate，只有显式 Accept 才能合并进该工作层。首版不支持任意层插入、多个活动工作层、自动
    rebase 或跨资产复制；试听 A/B 至少提供 Original、工作层结果与当前完整结果，导出 provenance 同时
    记录 Original identity、working-layer manifest 和下游 adjustment revision。
  - 渲染后频谱工作副本（独立合同，2026-08-15）：绝大多数修复应在 VFX 之前完成；若用户确实要
    擦除某个 VFX 或混音渲染所产生的伪影，不能把该操作塞回 Original-first `SpectralWorkingLayer`。显式的
    `RenderedSpectralWorkingCopy` 以内部 render 的内容 identity 和精确上游 adjustment revision 为不可变
    parent；创建仅接受仍为当前 revision 的 render，改动该 parent 后旧副本保留并明确标为不可用，绝不静默
    rebase。桌面在后台把当前已保存的完整调整渲染到 content-addressed private cache；副本有不可变 parent
    cache identity 和随确定性擦除提交原子替换的 current cache identity。用户在显式 Erase mode 中框选时，会
    将至多 512 个带时频范围、96 dB 衰减及 feather 参数的操作追加到同一 manifest，而不是每笔创建 Adjustment；
    当前 cache 和 manifest 一起提交。频谱预览可切换至该 cache，且提供明确的 rendered audition；整体旁路、
    整体移除、上游失效与重新冻结均保持显式。交付时可明确选择渲染修复副本；publication provenance 快照
    Original identity、working-copy parent/current render、manifest 与工具版本，因而后续擦除不会重写已交付
    文件的来源。上游失效后界面明确提供“冻结新的工作副本”。首版采用完整缓存重渲染而非虚假的像素/时频
    tile COW，因而不能声称局部编辑的性能优势；这个分支不属于首版修复工作层，也不应以“任意位置插层”
    弱化可追溯性。
  - 受约束参数工作台切片（2026-08-11）：编辑页保持“时间轨道在上、信号链在左、选中节点参数
    在右”的结构，但不再要求每个面板横向铺满窗口。信号链使用窄而稳定的轨道，普通恢复页、
    Dynamics、Space 与 Master 各自采用与内容匹配的可读宽度；只有 EQ 响应图获得更宽的可视区域，
    其滑块仍保持短而可精调。参数卡紧邻所选链节点，剩余空间作为安静背景；时间轨道与下方工作台
    的比例继续可拖动，底部 A/B 试听收敛为紧凑控制条。此切片只调整 presentation，不改变草稿、
    Undo/Redo、遮罩手势或 DSP 所有权，也不以更多全宽容器制造专业感。
- **M4 Audio Space**：声音相册：时间、人物、地点、声音类型、Revisit。
  - 声音带首个切片（2026-08-31）：Audio Space 把当前集合、搜索、排序和复合筛选所得的可播放
    Asset 投影为一盘暂态“声音带”，按结果顺序虚拟首尾相接；统一带头显示全局／单段时间，支持
    点击段落、跨段拖动和自然播完后连续进入下一段，实际试听仍逐段消费各 Asset 当前已保存的
    adjustment revision。切换集合或筛选会重建投影，声音带本身不持久化、不渲染长文件、不允许
    重排、叠加或混音；用户可把当前声音显式送入独立声音编排，双击段落仍进入单声音详情。
  - Revisit 首页首个切片（2026-08-13）：Audio Space 默认进入独立的“重温”入口，以 Catalog
    生成有界、来源锚定的导航快照，而不是在 QML 中重新推断用户历史。首页分开展示继续聆听、
    用户确认的声音相册、往年今日、最近聆听和资料库新内容；继续位置仍使用 Original／源时间，
    往年今日只比较原始录制日期的月日，用户相册封面只使用真实成员声音的波形，不制造照片或
    AI 封面。缺失原始文件不进入这些可播放集合，继续聆听与最近聆听互斥，各区均有固定上限；
    桌面层只将稳定 Asset ID 解析为已加载的声音墙投影。用户从重温页开始搜索时显式返回整个
    资料库，避免把首页推荐误解为搜索边界。本切片不依赖 Infer Runtime，不新增用户画像或隐藏
    的模型排序，也不宣称解决超大资料库的完整分页；后续应让相同 Catalog owner 提供游标化墙面
    投影，而不是扩大 Revisit 快照。
  - 聆听连续性首个切片（2026-08-12）：Catalog `20260812.3` 在用户状态中持久保存最近聆听时间
    与 Original／源时间锚定的恢复位置，和 Like、评分、Analysis、Adjustment revision 分离；声音墙
    增加“最近聆听”集合，卡片波形以克制的已听进度提示长期录音，检查器和单声音视图从同一位置
    继续。只有真实播放满 3 秒才产生用户事实，播放中每约 5 秒及暂停／停止时做有界 checkpoint；
    录音至少 60 秒、已听至少 10 秒且仍剩至少 10 秒并未超过 95% 时才保留恢复点，接近结尾自动
    清空，但最近聆听事实继续存在。该状态不依赖 Infer Runtime，不把试听写入 AI 证据，也不改变
    Original、处理方案或非破坏性编辑图。
  - 用户声音相册首个切片（2026-08-11）：Catalog 将用户相册与成员关系保存为独立 UserState
    事实，名称、封面声音、成员身份和修改时间不依赖可重建 Analysis。Audio Space 左侧把用户相册
    与 AI 建议相册分区呈现；用户可新建、重命名、删除相册，并从所选声音的浮动操作栏显式增删
    成员。AI 建议仍由时间、地点、事件和人物证据动态投影，情绪不参与相册规则；“保存建议”在
    单一事务中创建用户相册并快照当时的成员，后续模型重分析不会静默增删已确认成员。本切片不做
    人物身份合并、地理邻近聚类、规则持续同步、共享相册或跨设备同步。
- **M5 Sound Assembly**：从 Library 资产创建独立的多轨声音编排，保存不可变 revision，试听和
  离线导出消费同一准备／混合合同，并把每个 Clip 的 Original 与调整版本写入交付 provenance。
  - 首个完整编排模块（2026-08-31）：`SoundAssembly` 是独立于 `AdjustmentGraph` 的用户文档；
    一个文档包含最多 8 条有序音轨和 256 个 Clip，Clip 引用 Library `AssetId`、明确的 adjustment
    revision、该 revision 线性结果中的来源区间，以及编排时间位置、增益、声像、淡入／淡出和静音
    状态。轨道保存名称、增益、声像、Mute／Solo；Master 保存增益与可旁路 limiter。每次保存追加
    immutable assembly revision，旧 revision 与已经发布的 Mixdown 含义不随后续编辑改变。
    编排总长限制为 4 小时，使合法文档的 48 kHz stereo PCM24 输出始终落在 classic RIFF/WAVE
    的 32-bit data chunk 上限内；支持 RF64 前不接受只能保存、不能交付的超长文档。
  - 资料库多选可按“顺序”或“分层”创建编排；编排工作区提供文档列表、轨道增删／重命名、Clip
    移动、跨轨、复制、分割、裁剪、删除、增益／声像／淡化、轨道 Mute／Solo、时间轴缩放／滚动、
    播放头定位、完整 Undo／Redo、显式保存版本和 WAV Mixdown。重叠 Clip 作为普通可叠加声音参与
    混合；用户用两侧淡化形成 Linear／Smooth／Equal Power crossfade，不引入隐式顶层覆盖规则。
  - 每个唯一 `(AssetId, adjustment revision)` 在非实时准备阶段确定性渲染为私有 canonical 48 kHz
    stereo 来源；编排播放回调只从预混 SPSC ring 读取，离线 Mixdown 使用同一 `AssemblyPlan`、Clip
    包络、轨道／Master 增益、声像和 limiter。准备、播放与导出均可取消，失败不会发布半成品；输出
    经原子提交后才记录 assembly revision、所有 Original content hash、调整 revision 与最终文件
    hash。缺失 Original 或失效 revision 必须显式阻止准备，不静默改用最新版本。
  - 本里程碑不提供输入监听／录音、MIDI、节拍与速度网格、拉伸、插件宿主、发送总线、任意路由、
    Track effect rack、自动化关键帧或视频同步；这些不能通过空控件或被动 schema 预建。外部声音先
    作为普通资产进入 Library，编排结果作为派生交付存在，不改写任何输入 Original。
- **M6 Memory Contract**：只读 memory/render API 向上层开放（echo://asset/{uuid} 契约族；Shadow/Video 同契约，各自实现）。

### 当前状态校准（2026-08-13）

Echo 处于 **M0 已收口、M1 Runtime 音频证据链与长录音分层理解完成、M2 声音墙已具备
用户相册、可解释 AI 聚合和首个 provisional 自然语言检索、M3 已形成可试听、可测量、可保存版本并可离线导出的基础非破坏性处理
闭环并建立独立 Creative VFX 数据与执行域、M4 开始把 AI 相册候选提升为由用户确认的声音相册体验**。人物、地点、声音类型仍是模型
提示或展示维度，不应被描述为已经具备完整识别和关系系统；用户保存建议只确认当时的成员快照，
不反向确认人物身份或地点关系。M4 的成熟仍需要音频信号语义索引、人物关系和更完整的 Revisit
体验。

M5 的完成标准不是出现多条空轨道，而是一个编排可以从 Library 创建、保存、退出后重新打开、
试听、修改并原子导出；相同 revision 的试听与 Mixdown 必须使用相同 Clip／轨道／Master 数学，
Catalog 能完整解释输出引用的每个 Original 与 adjustment revision。

不把直接模型调用的数量当作里程碑进度；当前 text-evidence embedding 只能描述为 provisional
自然语言检索，不把它夸大为原始声音语义搜索；在 M3 前，不在实时播放路径加入任何 AI effect。

## 10. 垂直切片（判断 Echo 是否成立的标准）

```text
导入一段真实录音
→ waveform
→ Qwen3-ASR 文字 + timestamp
→ SenseVoice emotion/event
→ 声音墙并行浏览、点击文字定位声音
→ 搜索一句自然语言
→ 找到并播放真实片段
```

```text
从 Library 选择多段真实录音
→ 创建顺序或分层声音编排
→ 移动、裁剪、叠放并用淡化形成 crossfade
→ 保存 immutable assembly revision
→ 退出并重新打开同一版本
→ 试听与 WAV Mixdown 使用同一混合计划
→ Catalog 可追溯每个 Clip 的 Original 与 adjustment revision
```

## 11. 工程约定

- **平台**：先跑通 macOS（Apple Silicon）；架构上不为 Windows 设障碍，迁移成本应可控（Qt/C++/Rust 均可移植，MLX 只存在于 AI 层并被 InferenceBackend 隔离）。
- **License**：MIT。
- **测试拓扑**：私有不变量测试紧邻 owner（`<owner>/tests.rs`，owner 文件以 `#[cfg(test)] mod tests;` 收尾）；跨模块契约在 crate facade 的 `src/tests/<responsibility>_contract.rs`；crate 级 `tests/` 只放消费公开 API 的黑盒契约。
- **Catalog schema**：唯一规范格式为 `YYYYMMDD.N`（日期.当天版本号，例如 `20260809.4`）；catalog 打开当前 revision，或将明确支持的紧邻前序 revision 原子迁移到当前版本；不把无点整数编码暴露为产品或持久化身份。
- **格式**：Rust 用仓库 `rustfmt.toml`；C++/ObjC++ 用 `.clang-format`。
- **i18n**：英文原文为 canonical 消息身份，简体中文必须是完整产品呈现（与 Shadow 相同契约），技术 token 不翻译。
- **构建产物**：Cargo target / CMake build 目录放在仓库外的 `.echo-local-*`，不污染 worktree。
- **提交**：按里程碑自主提交；每次提交应可构建。

### 选区转写的证据边界（2026-09-20）

显式转写最多五分钟的原始声音区间，复用 Infer 的本地 ASR 与来源代理；结果带来源内容 hash、原始区间和实际模型/Job 身份。`SelectionTranscript` 单独持久化，不满足整段 ASR、摘要或索引的完成条件。界面在来源、选区或处理版本变化后丢弃迟到结果；只有当前请求可以接受证据。文字动作使用原始时间，按句段选择、试听、隐藏或保留，音频操作进入已有撤销历史。当前同步 ASR SDK 在返回前不暴露 Job ID；放弃结果不宣称已经取消 Infer 的计算。独立模式只操作私有工程 Catalog，不启动库工作池。

源处理改变裁剪或隐藏区域时，片段增益曲线通过 Original 区间重新映射到 prepared source 时间，保留幸存音频的增益；新恢复的音频使用 0 dB，原曲线仍可从旧编排版本恢复。拼接处最多使用持久化网格的 1 ms 过渡；超过关键点上限时整笔版本保存失败，不截断作者数据。

### 声音集产品命名（2026-09-20）

用户管理的音频集合统一称为“声音集”（Collection），AI 分组候选称为“建议声音集”。“磁带”继续表示当前声音集合的连续浏览与试听视图，多轨工程表示声音编排。此命名更新只改变产品文案；既有 album 标识、Catalog 数据及用户自定义名称保持兼容，历史里程碑中的旧称不表示新的集合类型。

### 2026-09-22：显式生成旁白候选

`generated_narration`（2026-09-26 并入 `generated_audio`）拥有用户编写的短旁白：最多 500 字，使用 Infer 的
`speech.synthesize` 与版本化普通话合成音色，仅允许本地、零费用、无 fallback 执行。
返回音频须为可解码 WAV、最多两分钟／32 MiB，并核对 Echo App、成功 Job、能力合同、
部署、模型构建和实际模型。生成文本不是转写，也不记为现场事件 Analysis。

候选保存在进程持有的临时目录，独立于工程的 media／cache；关闭面板丢弃候选并忽略迟到结果，
不声称已取消服务端执行。用户必须先试听，再显式采纳为素材；不自动插入轨道、加入记忆库或
发布聆听版本。素材面板可采纳到当前项目并选择是否全局收藏，独立编辑只存当前工程。

采纳重新校验候选字节，写入 Catalog 旁的持久 `media/generated`，在同一事务发布来源、素材
身份及不可清除的生成记录。记录完整请求、实际模型执行证据、时间与 BLAKE3 音频身份；不会
注册自动分析任务。磁带过滤、编排来源传播、工程保存和 WAV／FLAC 来源声明沿用现有链路。
此类 Runtime 生成标记不能通过清除手动标签移除；它证明生成来源，不证明旁白内容真实。
环境声生成在 2026-09-26 切片以独立能力接入；缺口补全、延长与音色选择仍是后续切片，不由语音合成接口代替。

### 2026-09-22：工程历史比较与旁白多候选

工程历史读取 Catalog 的不可变编排修订，按每页 50 条倒序获取摘要，选中时才解析精确来源。
`AssemblyHistoryDialog` 与 `AssemblyVersionComparison` 拥有比较呈现和按需试听：显示当前草稿
相对已存版本的轨道、片段位置／范围／处理版本／混音／包络及标记变化，独立播放通道支持
相同时间位置 A/B。比较不保存草稿、不发布新修订、不更换记忆库聆听版本。恢复旧版本进入
现有撤销历史，保留旧来源的精确调整版本；随后保存才追加修订。历史记录不冒充已保留的聆听版本。

旁白生成器最多持有三个独立临时候选，逐次显式生成；选中、移除、失败重试与生成记录由
`GeneratedNarrationController`（2026-09-26 演进为 `GeneratedAudioController`）统一持有。失败保留此前候选，每个候选分别试听后才允许采纳，
采纳捕获选中候选，结束后释放整组临时文件。编辑输入只作用于下一次生成；不批量调度模型，
不保证多个执行产生不同内容，关闭面板仍丢弃候选并忽略迟到结果。

### 2026-09-22：音频格式与统一交付

扫描器、文件选择器共用 `audio_formats` 的扩展名候选表，覆盖常用无损、有损、录音与视频容器；
实际可用性仍以 FFmpeg 探测、解码为准。MKA／WebM 的轨道标签与容器时长由同一输入 owner
解析，禁止把未知时长当成无符号超长音频。手动导入、拖放和独立编辑命令行入口显式选择
多音轨容器中的一条音频轨；单轨保持原路径。选轨先按 SHA-256 完整保留容器，再无重编码
复制为 MKA，写入原容器身份、原名与 stream index。工程保存携带完整容器与选轨文件，
不改原字节、不自动提升为记忆；目录自动扫描暂时仍选第一条音频流。

单段、频谱工作副本、多轨与批量交付共用 WAV PCM16／PCM24／float32、FLAC24、MP3、M4A AAC
编码 owner，支持 44.1／48／96 kHz（有损格式为 44.1／48）、单／双声道，以及有损 128／192／
256／320 kbps。现有 DSP 保持 48 kHz 双声道，输出采样率是交付重采样，不宣称原生 96 kHz
处理。WAV 使用 FFmpeg RF64 auto；有损响度测量描述编码前 PCM。保存到记忆与内部预览仍使用
原有无损工作规格，外部交付设置不改变原始声音或工程处理精度。

Catalog `20260922.3` 原子扩展交付格式约束并保留旧记录 ID、来源引用和已保留聆听版本。
压缩格式 bit depth 记为 0，真实交付采样率、声道、帧数与内容身份随输出持久化；批量恢复
保存完整输出选项。所有输出格式沿用显著的生成来源声明和重新导入传播。格式回归使用本地
确定信号；APE／AMR 和实际超过 4 GiB 的物理导出暂不纳入自动样本矩阵，不把扩展名候选冒充
已验证的完整格式兼容性。

语音转写／对齐对模型不直接接受的容器使用短生命周期 16 kHz 单声道 WAV 代理，复用现有
十分钟有界解码。代理在请求结束或失败后清理，生成前后核对 Original 内容身份，不作为新
记忆或素材入库。分析代理按输出帧时间裁剪并刷出重采样尾部；来源时间仍锚定原始声音。

ADTS AAC／ASF WMA／Opus 的编码延迟、预跳样本与估算时长不能作为精确编辑边界；首次探测
以有界缓冲解码获得实际样本数与起点，最多缓存 32 个文件身份对应的标量结果。首次探测可能
比只读头部慢，后续试听与导出复用结果，不保留整段 PCM。压缩音频定位先读入解码所需的
前置帧，再按原始时间发布目标范围，避免整段或中途裁剪交付出现短读。

对毫秒级容器时间戳，首次从非零位置裁剪采用解码并丢弃前缀保证交付样本完整；交互定位
仍使用索引和解码预读。此类长文件从较晚位置裁剪会增加准备时间，内存使用保持有界。

### 2026-09-22：独立编辑首页与最近工程

首页将打开音频、打开工程和生成旁白合为一排入口，下方直接呈现有界、虚拟化的最近工程列表。
已保存工程在成功打开／保存时写入最多 40 条的本地路径索引，按最近使用时间排序，正常关闭后
仍可重开；这是独立编辑历史，不创建记忆库身份。多窗口使用锁和原子替换更新索引；离线／移动
的文件暂不显示，不主动擦除记录。测试环境的索引跟随隔离会话根目录。

可恢复编辑与已保存工程明确区分，前者显示工程／声音名称、来源数量和 Catalog／WAL 的
实际修改时间；两者按各自的时间合并显示。后台扫描只读摘要，不迁移工程；忽略空工程、正在
使用的工程和非独立编辑目录，不删除恢复数据。锁文件的创建时间不能冒充编辑时间。
桌面自动验证的工程目录随测试素材隔离，手动调试也可指定独立会话目录，避免污染用户恢复历史。

### 2026-09-22：转写交付与工程编辑状态

转写面板支持复制完整识别文本及 TXT／SRT／WebVTT 导出。字幕以当前证据记录的原录音时间为准，
不冒充剪辑后成片的字幕；缺少有效句段时间时仍可阅读和导出文字，不推造时间。
`TranscriptExportMenu` 拥有导出选择与固定快照，`TranscriptExportController` 拥有格式验证、
原文件保护与原子写入。操作不修改录音或转写证据。

载入来源草稿期间不发布脏状态，恢复参数时合并派生比较；只读资产刷新不再标记工程修改，
实际写入通过 `projectContentChanged` 单独通知，生成素材采纳仍计入工程修改。

### 2026-09-23：精确导航与选中转写交付

`Timecode` 与 `TimeRangeDialog` 拥有秒／时分秒解析、毫秒精度、当前来源边界和上下文失效。
单音入口只建立选区并适配视图，多轨入口只定位播放头，均不触发文档修改或自动播放。裁剪
改变后，选区约束到仍可用的来源；空选区同时关闭循环。时间轴的播放与 I/O 快捷键不截获
带 Ctrl／Command／Alt 的系统输入。

转写交付可选完整记录或当前勾选的句段／对齐单元，保留原始时间，不应用编辑边界余量，
也不填补被排除的文字。打开保存对话框时固定所选文字与来源；后续筛选不改变正在导出的
内容。超过五分钟的选区在提交推理前给出说明。
