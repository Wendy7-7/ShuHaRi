# 更新日志

## v1.5.12（2026-12-15）迁移性自动重跑 + 符号链接/重解析点防护 + 浏览器 Pyodide 判题
- `acceptance_check` 新增**迁移性自动重跑**：无阻断且策略可自动校验时，在临时目录写入同结构新数据（alpha/beta/gamma，含重复/缺考/2024 年等）运行 `submission/pipeline.py`（60 秒超时），校验新生成的 `cleaned.csv`、`summary.csv`（keep/impute: ALPHA 85/2/2、BETA 60/1/3、GAMMA 70/1/1；drop: BETA total_n=1）；非零退出/超时/缺产物/数值不符 → 阻断性错误，Python 或 pandas 不可用 → 待复核
- 新增 2 个 Rust 迁移性单测（真跑 stdlib Python 脚本：正确泛化通过、硬编码原答案被判 `migration_failed`）；CI build-and-test 增加 setup-python 3.13 + pandas 以保证单测实际执行
- `teachingsync` 扫描教学材料时跳过符号链接与 Windows 重解析点（junction 等），不跟随目录外内容；新增 Windows junction 单测（无权限创建时跳过）
- 浏览器预览 `dev-mock`：`judge` 改为懒加载 Pyodide（CDN，含 pandas）真实执行 Python 并按 stdout/expect_csv/expect_file 校验；CDN 加载失败才回退模拟并在 actual 标明（仅 dev 模式，不影响 exe；本沙箱未联网实测）
- README 更新迁移性约定与期望值

## v1.5.11（2026-12-15）impute 策略分支自动校验（group_median / group_mean）
- `acceptance_check` 新增两条独立验证分支：
  - `{"missing":"impute","impute_method":"group_median","denominator":"total"}` → SJTU 84.75/3/4
  - `{"missing":"impute","impute_method":"group_mean","denominator":"total"}` → SJTU 83.67/3/4
  - 口径：按校有效分数中位数/均值填补缺失，`avg_score` 分母为组内全部行（含填补），`valid_n` 只计原始有效分数（填补不算真实观测）
- 未知 `impute_method`、未支持组合仍标待复核；新增 3 个 Rust 单测（median 分支、mean 分支、未知方法待复核），验收相关测试共 11 个
- README 补充 impute 分支口径与期望值

## v1.5.10（2026-12-15）开放策略 drop 分支自动校验 + 单元内联学习页
- `acceptance_check`：`policy.json` 的 `missing:"drop", denominator:"valid"` 接入独立校验分支（NUAA total_n=1、SJTU total_n=3）；`keep` 仍为基线；`impute` / `denominator:"total"` 等仍标待复核；未支持/缺失策略只做 summary 结构校验、不做数值误判
- 新增 3 个 Rust 单测（drop 分支、total 分母待复核、完整匹配资产通过），共 8 个验收相关测试
- 学习地图新增「内联学习」面板：目标/美赛用途、教程摘录（前 26 行）、数据预览（前 5 行）、对应题 starter 代码、最近判题输出与最高提示级别，就近呈现
- README 更新策略分支说明

## v1.5.9（2026-12-15）综合验收交付物自检（阻断性错误 / 待复核 / 质量建议）
- 新增 Rust 模块 `acceptance.rs` 与命令 `acceptance_check`：检查 `submission/` 的 `pipeline.py` / `cleaned.csv` / `summary.csv` / `data_notes.md`（≥3 条结论）、默认口径 summary 数值（容差 0.01）、原始数据 SHA-256 未被修改
- `policy.json`：默认口径自动校验；`drop`/`impute`/缺失字段/缺文件 → 待复核（不判错）；质量建议不阻断；迁移性重跑提醒列为质量建议
- 学习地图页新增「综合验收交付物自检」按钮与分级结果面板；pandas_kit README 增加交付约定
- 5 个 Rust 单元测试覆盖：正常交付、缺件+错数、不支持策略→待复核、缺 policy→待复核、原始数据哈希篡改/一致

## v1.5.8（2026-12-15）课程一致性校验修复（Windows CRLF 哈希归一）
- `test-course-consistency.py`：数据资产 SHA-256 在行尾统一为 LF 后计算，修复 Windows CI 检出 CRLF 导致 level1 哈希不匹配、content-check 失败
- 同步更新 `pandas_course_meta.json` 的 level1（及说明）哈希口径

## v1.5.7（2026-12-15）课程元数据/一致性校验 + 复习调度 + 迁移回退测试
- 新增课程元数据 `mcm/pandas_course_meta.json`：schema 1.1、内容版本 1.2、7 个数据资产 SHA-256、15 单元题号/判题类型/验证状态、复习间隔 1/3/7/14 天、缺失值政策
- 新增 `scripts/test-course-consistency.py` 并加入 CI `content-check`：校验 15 单元、13 题、7 资产哈希、教程引用存在、判题类型与前端学习地图映射一致
- 学习地图复习调度：passes 次数决定间隔（1/3/7/14 天），失败立即待复习；新增「稍后复习（3 天）」手动延后；单元任务可展开查看提示
- `teachingsync`：新增从备份恢复回退函数 `restore_from_backup`；新增回退单测与目标不可写失败单测

## v1.5.6（2026-12-15）学习地图 + 进度记录 + 判题分级
- 新增「学习地图」视图（顶栏入口）：读取 `mcm/pandas_course.json` 展示 15 单元；按证据计算状态：未开始 / 跟做完成 / 独立完成 / 迁移通过 / 待复习（通过后超过 7 天或最近一次未通过）
- 新增学习进度记录 `progress_v1`（题目 id、内容版本、尝试次数、普通通过、变体通过、最高提示级别、最近结果与时间）；读过教程记录 `viewed_days_v1`；兼容旧 `solved_ids`
- 判题结果按严重性分级显示：阻断性错误（答案错误/产物不符/运行错误/超时）与待复核（判题服务错误不判为答错）
- 学习地图每单元可打开教程（跳转「学习」阅读器）或去题库练习；练习页判题自动记录证据
- 浏览器预览模式（`npm run dev`）增加课程 JSON 与手把手教程的模拟文件

## v1.5.5（2026-12-15）P2 核心路径补齐 + 变体扩展
- 新增 `py-mcm-12`「Day 9 筛选与导出」：expect_csv 结构化校验 + 2 组变体
- 新增 `py-mcm-13`「Day 14 一键完整流程（综合迁移任务）」：清洗→缺失值→去重→筛选→分组汇总→导出，expect_csv + 2 组变体
- `py-mcm-04/07/10/11` 等核心题补齐变体（换数据防背答案），全部变体参考解与硬编码失败测试通过
- CI 新增独立 `content-check` job（安装 pandas 跑 `scripts/test-pandas-content.py`）+ 支持 `workflow_dispatch` 手动触发

## v1.5.4（2026-12-15）中文路径修复 + 判题 Python 探测 + 保存状态
- 修复中文用户名机器判题 `os error 3`：`find_tool` 不再解析 GBK 编码的 `where.exe` 输出，改为直接遍历 PATH 目录（附带不再弹出控制台窗口）
- Python 自动探测：优先选择能 `import pandas` 的解释器，并把它的目录注入终端 PATH（一键运行不再撞上没装 pandas 的 venv / 商店占位符）
- 判题/编译子进程加 `CREATE_NO_WINDOW`，加载模块时不再闪黑窗
- 编辑器新增「保存」按钮 + 「已保存 HH:MM / 未保存」状态
- 设置弹窗新增「工作区」区块：显示当前路径、更换工作区、更新教学材料（覆盖前备份）
- 学习记录持久化回归测试（重启后 solved_ids / mistakes / teach_state 仍在）
- DeepSeek 预设默认模型改为 deepseek-flash

## v1.5.0（2026-11-23）语言包插件化 + 插件规范
- 语言模块插件化：基础包 15MB + 按需安装语言包（python/c-cpp/java/go/node）
- **PLUGIN_SPEC.md v1**：第三方语言零改动接入（judge 执行器注册表）
- 安装器四道闸：spec_version 校验 / id 校验 / 路径穿越防护 / 坏题容错
- 工作区种子：首次启动自动从 workspace-template 播种
- 修复：卸载不删 bank 物理文件（重启复活）；工具链徽标装包不刷新

## v1.4.0（2026-11-22）教学闭环深化
- 变体重做：错题换数据重练（20 道题程序化生成变体），防背答案
- 关卡式解锁：知识点依次开锁 + 自由模式
- AI 点评：判题全过一键点评代码风格
- 统计模块：6 道 scipy 题（描述统计→t 检验→curve_fit→solve_ivp），美赛第 4 阶段
- Rust 单元测试 5/5；GitHub Actions CI；精简版 13MB

## v1.3.0（2026-11-22）多语言
- 新增 SQL（内嵌 SQLite 零依赖）、Go、JavaScript 判题，共 7 语言 59 题
- Go 判题持久 GOCACHE（修复首用例超时）

## v1.2.0（2026-11-22）matplotlib
- 存图判题：expect_file 产物校验 + PNG dpi 直读（300dpi 强制）
- 5 道"论文图表"任务（折线/柱状/散点/双 Y 轴/标注）

## v1.1.0（2026-11-22）pandas 美赛模块
- contains 判题模式 + 数据集沙盒（判题自动复制 mcm/ 数据）
- 10 道 pandas 任务（真实"脏数据"教学）+ 美赛教练提示词

## v1.0.0（2026-11-21）首个正式版
- C/C++/Python/Java 四语言判题（静态编译、超时沙盒）
- 题库 30 题、错题本、考试模式、统计、徽章
- AI 教练（分级提示、判题上下文注入、流式输出）
- 便携版（U 盘零安装）、每日备份、崩溃日志
- 测试书 80 条用例全绿
