# 更新日志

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
