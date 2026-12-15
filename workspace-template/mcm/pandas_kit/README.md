# pandas 学习套件（美赛 2027 备赛 · 第 1 关）

适用对象：Python 学到函数、没写过项目、没学过概率统计的初学者。
目标：在美赛里独立完成"读入 → 清洗 → 合并 → 汇总 → 导出"这条数据处理链。
不包含：MultiIndex、时序重采样、性能优化、机器学习。这些本次用不上。

本套 CSV 均为教学模拟数据，学校与专业名称不代表真实表现。本模块仅检验 pandas 数据处理与解释能力，不代表统计建模或完整美赛能力。

## 一、这套材料有什么

**新手请直接从 `手把手/` 文件夹开始**，那是为零基础/遗忘较多的人写的逐行教程，每一步都附真实运行输出。

| 手把手教程 | 内容 |
|---|---|
| `手把手/00_环境与准备.md` | 终端、工作目录、装包、运行方式、报错读法 |
| `手把手/01_Python速成补课.md` | 只补 pandas 用得上的 Python 语法，附自测 |
| `手把手/02_读入与查看.md` | Day 1：read_csv、head、取列取行 |
| `手把手/03_数据体检.md` | Day 2–3：类型、缺失、重复、写法不一致 |
| `手把手/04_清洗上_列名与数值.md` | Day 6–7：strip/upper、to_numeric |
| `手把手/05_清洗下_去重与缺失值.md` | Day 8：去重、缺失语义、可选估计与标记、transform |
| `手把手/06_筛选与导出.md` | Day 9：布尔筛选、& 与括号、排序、to_csv |
| `手把手/07_合并两张表.md` | Day 10：merge、how、validate、concat |
| `手把手/08_分组汇总groupby.md` | Day 11–13：groupby、agg、占比、idxmax |
| `手把手/09_串成pipeline.md` | Day 14–15：一键复现、期末维持方案 |

教程里的每一步输出都在本机 Python 3.13 + pandas 3.1.1 上实际运行核对过。

## 二、原有材料（作为配套练习使用）

| 文件 | 用途 |
|---|---|
| `README.md` | 本文件，先读 |
| `讲义.md` | 教程正文。每个方法都写清"干什么 / 美赛用在哪 / 示例 / 坑" |
| `速查表.md` | 打印或开在旁边的 cheatsheet，做题时允许看 |
| `week1.py` / `week2.py` / `week3.py` | 每周任务，细到 Day1–Day15，含提示 |
| `week1_answers.py` 等 | 参考答案，**全部运行验证过**，做完再对 |
| `exam.py` / `exam_answers.py` | 可选综合练习，用另一份模拟数据 |
| `pipeline.py` | 第 9 课的完整流程参考实现，已运行验证 |
| `开放任务.md` | Day 15 之后做：不给步骤、只给问题，训练"自己决定怎么分析" |
| `mcm/pandas_kit/data/`（从工作区根目录看） | 练习数据，故意埋了脏数据，**不要手工改 CSV，用代码解决** |

**关于题库里的 13 道题**：应用题库中的 `Day 1`–`Day 10` 沿用早期 10 天版本的内容编号，**与下面 15 天的日程不是一一对应**。做题时以题目内容为准，对应关系如下：

| 题号 | 题目 | 对应当前日程 |
|---|---|---|
| py-mcm-01 | 第一次读入赛题数据 | Day 1 |
| py-mcm-02 | 列名里藏着的空格 | Day 6（列名与字符串清洗） |
| py-mcm-03 | 找出完全重复的行 | Day 3 / Day 8 |
| py-mcm-04 | 每列缺了多少个值 | Day 2（数据体检） |
| py-mcm-05 | 同一所学校有 4 种写法 | Day 3 / Day 6 |
| py-mcm-06 | 把「缺考」变成真正的缺失 | Day 7（数值转换） |
| py-mcm-07 | XJTLU 的平均分是多少 | Day 11（groupby 基础） |
| py-mcm-08 | 合并两表时多出来的那一行 | Day 10（merge 合并） |
| py-mcm-09 | 先去重再合并 | Day 10（merge 合并） |
| py-mcm-10 | 哪所学校平均分最高 | Day 11–12（分组汇总） |
| py-mcm-11 | 多指标汇总并导出（结构化校验 + 变体） | Day 11–12、Day 14 |
| py-mcm-12 | 筛选与导出（结构化校验 + 变体） | Day 9（筛选与导出） |
| py-mcm-13 | 一键完整流程（综合迁移任务） | Day 14 |

题目里「按 Day 2 的方法清理列名」「在 Day 8 基础上」这类指代，指的是**题号顺序**，不是当前日程编号。

## 三、开始前的环境准备（只做一次）

**第 1 步：先跑自检**

在工作区根目录执行：

```bash
python mcm/pandas_kit/check_env.py
```

它只读文件、不改任何东西，检查 5 项：Python 版本、pandas、数据文件、当前目录、试读数据。

- 最后一行显示 `环境正常，可以开始 Day 1` → 直接跳到「四、怎么学」
- 某项显示「失败」→ 它会在下面直接写「该敲什么命令修」，照着做，再跑一次

> 在 VS Code 里右键这个文件 → 运行也可以；脚本会自己找到数据位置，不要求你在哪个目录。

**第 2 步：只有自检提示 pandas 未安装时才看这里**

```bash
python -m pip install pandas
```

注意：本机 `pip` 和 `python` 可能不是同一个环境，**必须用 `python -m pip`**。
装完**关掉终端重新打开**，再跑一次自检——不重启终端可能还是旧环境。

**为什么先自检**：`ModuleNotFoundError: No module named 'pandas'`（没装）和 `FileNotFoundError`（目录不对）是初学者最容易卡住的两个报错。自检会一次告诉你是哪一个，不用自己猜。

**运行位置很重要**：本应用的一键运行和判题都把工作区根目录作为当前工作目录，所以数据路径统一写 `mcm/pandas_kit/data/xxx.csv`。在终端手动运行时，也要先进入工作区根目录；如果报 `FileNotFoundError`，先检查当前目录，不是立刻改代码。

## 四、怎么学：四遍法

每个方法都走四步，缺一步效果减半：

1. 看一遍（讲义）
2. 照着敲一遍（不许复制粘贴）
3. 合上讲义默写一遍
4. 换个数据或换个条件再做一遍

每次学习 45–60 分钟的结构：
5 分钟默写昨天内容 → 25 分钟当天任务 → 20 分钟换数据复做 → 5 分钟写三行踩坑笔记。

## 五、日程总表

| 时间 | 内容 | 文件 | 过关标志 |
|---|---|---|---|
| Day 1 | 环境 + 读入 CSV | week1.py | 打印出行列数 |
| Day 2 | 数据体检：类型、缺失、统计 | week1.py | 说出每列的问题 |
| Day 3 | 重复行、唯一值 | week1.py | 找出同校的多种写法 |
| Day 4 | 列名与数据类型 | week1.py | 解释 Score 为什么是文本 |
| Day 5 | 第 1 周综合 + 复盘 | week1.py | 写出 5 条数据问题清单 |
| Day 6 | 列名与字符串清洗 | week2.py | 同校只剩一种写法 |
| Day 7 | 数值转换 | week2.py | 会用 errors="coerce" |
| Day 8 | 去重 + 缺失值处理 | week2.py | 能解释行数变化和填充理由 |
| Day 9 | 条件筛选 + 导出 | week2.py | 导出文件不多索引列、不乱码 |
| Day 10 | merge 合并 | week2.py | 合并行数符合预期 |
| Day 11 | groupby 基础 | week3.py | 按学校求平均 |
| Day 12 | 多指标 agg | week3.py | 一次出均值和计数 |
| Day 13 | 多键分组 + 占比 + 排序 | week3.py | 出三张汇总表 |
| Day 14 | 串成 pipeline | week3.py | 一键跑完全流程 |
| Day 15 | 复盘 + 模拟验收 | week3.py | 不看讲义重做 Day14 |
| 期末三周 | 每周 30 分钟重跑 pipeline | — | 不回退到零基础 |
| 1 月 4 日前 | 可选45分钟挑战，允许速查 | exam.py | 通过标准见 exam.py |

## 六、三条铁律

1. 不要刷整套视频教程。讲义是字典，卡住再查。
2. 先读异常类型与消息，再沿 traceback 找自己的文件和行号；链式异常需看完整上下文，不是永远只看最后两行。
3. AI 可以帮你写，但你必须自己复写一遍并能改动。

## 七、文件清单（旧文件说明）

本套件是完整版。早期的 `week1_3_tasks.py` 和 `answers.py` 已归档到 `mcm2027/_archive/`，仅作留档，请以本目录为准。
`docx/` 目录是所有教程的 Word 版（历史快照，未同步本次文字修订，请以 Markdown 与 .py 为准）；`mcm/pandas_kit/data/` 随套件提供原始练习数据，运行脚本会在其中生成输出（路径均相对工作区根目录）。`week2_answers.py` 生成 `level1_clean.csv`；`pipeline.py` 生成 `merged_clean.csv` 和 `summary_by_school.csv`；`exam_answers.py` 生成 `exam_summary.csv`。这些脚本会覆盖同名输出文件；仅在确认是脚本生成物时再删除，勿删除原始 CSV；需要重建时运行对应脚本，不能用 `pipeline.py` 代替全部流程。
数据文件分工：`level1_*` 用于第 1–2 周，`level2_*` 用于第 2–3 周，`practice_*` 用于课后练习，**`exam_*` 为可选综合练习数据，可查速查表并修改任务**。

## 八、综合验收交付物自检（`submission/`）

在「学习地图」页点 **综合验收交付物自检**，会对工作区下 `submission/` 做确定性分级检查（不给总分、不替代人工复核）：

- 必需交付：`pipeline.py`、`cleaned.csv`、`summary.csv`、`data_notes.md`（至少 3 条结论条目）；缺任何一项 → **阻断性错误**
- `summary.csv` 默认口径列：`school,avg_score,valid_n,total_n`（按 2025/2026、去重后分组，容差 0.01）；数值不符 → **阻断性错误**
- 原始数据 `level1_contest_raw.csv` 的 SHA-256 与 `mcm/pandas_course_meta.json` 不一致 → **阻断性错误**（原始数据只读）
- `submission/policy.json`：支持自动校验的分支（`denominator` 必须写明）：
  - `{"missing":"keep","denominator":"valid"}`：保留缺失行（NUAA total_n=2、SJTU total_n=4）
  - `{"missing":"drop","denominator":"valid"}`：分组前删除 Score 缺失行（NUAA total_n=1、SJTU total_n=3）
  - `{"missing":"impute","impute_method":"group_median","denominator":"total"}`：按校有效分数中位数填补缺失，`avg_score` 以组内全部行（含填补）为分母；`valid_n` 仍只计原始有效分数（填补不算真实观测）；SJTU 期望 84.75/3/4
  - `{"missing":"impute","impute_method":"group_mean","denominator":"total"}`：同上但用均值填补；SJTU 期望 83.67/3/4
  - 其余（未知 `impute_method`、`missing:"keep"+"total"` 等组合、字段不全、文件不存在/非法 JSON）→ **待复核项**（不判你答错，需人工复核）
- 命名、注释、说明完整性等 → **质量建议**（不阻断通过）
- **迁移性自动重跑**：当全部必需项无阻断、策略可自动校验时，会在临时目录写入同结构新数据（`alpha/beta/gamma` 三校，含重复行、大小写空格、缺考/空值、2024 年）并运行 `pipeline.py`（工作目录=该临时目录，读取 `mcm/pandas_kit/data/level1_contest_raw.csv`，需生成 `cleaned.csv` 与 `summary.csv`）：
  - keep / impute 口径期望：ALPHA 85 / 2 / 2、BETA 60 / 1 / 3、GAMMA 70 / 1 / 1；drop 口径 BETA total_n=1
  - 非零退出、超时（60 秒）、缺少产物或数值不符 → **阻断性错误** `migration_failed` / `migration_timeout`
  - 找不到带 pandas 的 Python 或环境缺包 → **待复核项** `migration_unverified`（不判错）
- 补充：`pipeline.py` 是完整流程入口（原数据与迁移重跑共用），`cleaned.csv` 需有表头与数据行
