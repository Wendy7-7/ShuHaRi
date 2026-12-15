// 仅开发模式、且不在 Tauri 里运行时启用：给前端一个最小后端替身，
// 让界面可以在普通浏览器里打开做交互检查（不代替真实判题/PTY 测试）。
/* eslint-disable @typescript-eslint/no-explicit-any */

const WS = "/demo-workspace";
const KV_KEY = "shuhari_web_kv";

function loadKv(): Record<string, string> {
  try {
    const raw = localStorage.getItem(KV_KEY);
    const obj = raw ? JSON.parse(raw) : {};
    if (!("onboarding_done" in obj)) obj.onboarding_done = "1";
    return obj;
  } catch {
    return { onboarding_done: "1" };
  }
}
let kv: Record<string, string> | null = null;
function kvStore(): Record<string, string> {
  if (!kv) kv = loadKv();
  return kv;
}
function persistKv() {
  try {
    localStorage.setItem(KV_KEY, JSON.stringify(kvStore()));
  } catch {
    /* ignore */
  }
}

let files: Record<string, string> | null = null;
function fs(): Record<string, string> {
  if (!files) {
    files = {
      "README.md": "# ShuHaRi 网页测试环境\n\n这是浏览器里的界面测试环境（后端为模拟器，不代表真实判题）。\n\n- 左侧可打开文件\n- 右侧编辑器带保存按钮\n- 顶栏「设置」里可看到工作区区块\n- 「题库练习」会加载 13 道 pandas 题\n",
      "mcm/pandas_kit/README.md": "# pandas 美赛模块\n\n13 道题，含结构化校验题。\n",
      "mcm/pandas_kit/week1.py": "import pandas as pd\n\nprint('week1')\n",
      "mcm/pandas_kit/week2_answers.py":
        'import pandas as pd\n\n# 网页测试环境示例文件\ndf = pd.read_csv("mcm/pandas_kit/data/level1_contest_raw.csv")\ndf.columns = df.columns.str.strip()\nprint(df.shape)\n',
      "mcm/pandas_kit/data/level1_contest_raw.csv":
        "Team ID, School ,Year,Score,Members\nT01,XJTLU,2024,88,3\n",
      "practice/hello.py": "print('hello')\n",
    };
    // 课程地图和教程在浏览器预览里也能打开
    const courseMods = import.meta.glob("../workspace-template/mcm/pandas_course.json", {
      eager: true, query: "?raw", import: "default",
    }) as Record<string, string>;
    for (const raw of Object.values(courseMods)) files["mcm/pandas_course.json"] = raw as string;
    const tutMods = import.meta.glob("../workspace-template/mcm/pandas_kit/手把手/*.md", {
      eager: true, query: "?raw", import: "default",
    }) as Record<string, string>;
    for (const [k, raw] of Object.entries(tutMods)) {
      const name = k.split("/").pop() ?? "";
      files[`mcm/pandas_kit/手把手/${name}`] = raw as string;
    }
  }
  return files;
}

function relOf(p: string): string {
  const norm = (p || "").replace(/\\/g, "/");
  if (norm === WS) return "";
  if (norm.startsWith(WS + "/")) return norm.slice(WS.length + 1);
  return norm.replace(/^\/+/, "");
}

let questions: any[] | null = null;
function bank(): any[] {
  if (!questions) {
    const mods = import.meta.glob("../workspace-template/bank/py-mcm-*.json", {
      eager: true,
      query: "?raw",
      import: "default",
    }) as Record<string, string>;
    questions = Object.values(mods)
      .map((raw) => JSON.parse(raw as string))
      .sort((a, b) => String(a.id).localeCompare(String(b.id)));
  }
  return questions;
}

const callbacks = new Map<number, (msg: any) => void>();
let cbSeq = 1;

function mockInvoke(cmd: string, args: any = {}): any {
  switch (cmd) {
    case "app_info":
      return {
        version: "1.5.5-web",
        portable: false,
        exeDir: "/demo",
        dataDir: "/demo/Data",
        defaultWorkspace: WS,
        toolDirs: [],
      };
    case "kv_get":
      return kvStore()[args.key] ?? null;
    case "kv_set":
      kvStore()[args.key] = args.value;
      persistKv();
      return null;
    case "read_file": {
      const rel = relOf(args.path);
      if (!(rel in fs())) throw new Error(`文件不存在: ${args.path}`);
      return fs()[rel];
    }
    case "save_file": {
      fs()[relOf(args.path)] = args.content;
      return null;
    }
    case "list_dir": {
      const base = relOf(args.path);
      const prefix = base ? base + "/" : "";
      const entries = new Map<string, { name: string; path: string; is_dir: boolean }>();
      for (const key of Object.keys(fs())) {
        if (!key.startsWith(prefix)) continue;
        const rest = key.slice(prefix.length);
        if (!rest) continue;
        const [head, ...tail] = rest.split("/");
        const full = `${WS}/${prefix}${head}`;
        if (!entries.has(head)) {
          entries.set(head, { name: head, path: full, is_dir: tail.length > 0 });
        }
      }
      return Array.from(entries.values()).sort((a, b) =>
        a.is_dir === b.is_dir ? a.name.localeCompare(b.name) : a.is_dir ? -1 : 1,
      );
    }
    case "rename_file": {
      const oldRel = relOf(args.oldPath);
      const content = fs()[oldRel];
      if (content === undefined) throw new Error("文件不存在");
      delete fs()[oldRel];
      const dir = oldRel.includes("/") ? oldRel.slice(0, oldRel.lastIndexOf("/") + 1) : "";
      const newRel = dir + args.newName;
      fs()[newRel] = content;
      return `${WS}/${newRel}`;
    }
    case "delete_file": {
      delete fs()[relOf(args.path)];
      return null;
    }
    case "import_bank":
      return bank().length;
    case "list_questions":
      return args.lang ? bank().filter((q) => q.lang === args.lang) : bank();
    case "list_langpacks":
    case "list_custom_langs":
    case "list_exam_results":
    case "list_mistakes":
      return [];
    case "install_langpack":
    case "uninstall_langpack":
    case "save_exam_result":
    case "add_mistake":
    case "resolve_mistake":
    case "resolve_mistake_by_question":
      return null;
    case "create_exam":
      return {
        id: 1,
        title: args.title,
        lang: args.lang,
        duration_min: args.durationMin,
        question_ids: bank().slice(0, args.count).map((q) => q.id),
      };
    case "check_toolchain":
      return { gcc: false, "g++": false, python: true, java: false, go: false, node: true };
    case "judge": {
      const cases = Array.isArray(args.cases) ? args.cases : [];
      return cases.map((c: any, i: number) => ({
        index: i,
        pass: true,
        status: "通过（网页测试模拟）",
        expected: c.expected_stdout || null,
        actual: c.expected_stdout || "已生成产物（网页测试模拟）",
        time_ms: 1,
      }));
    }
    case "ai_chat":
      return "（网页测试环境）AI 助教模拟回答：先看看题目里的报错信息。";
    case "ai_chat_stream": {
      const ch = args.onChunk;
      const cb = ch && callbacks.get(ch.id);
      if (cb) {
        cb({ index: 0, message: "（网页测试环境）AI 助教模拟流式回答。\n" });
        cb({ index: 1, end: true });
      }
      return null;
    }
    case "sync_teaching_materials":
      return { updated: 0, skipped: 13, backup: "", same: true };
    case "acceptance_check":
      return {
        passed: false,
        blocking: [],
        review: [
          {
            code: "policy_missing",
            message: "（网页测试模拟）未找到 submission/policy.json：口径待人工复核（不判错）",
          },
        ],
        suggestions: [
          {
            code: "migration_not_checked",
            message: "（网页测试模拟）请用新数据重跑 pipeline.py 确认迁移性（未自动验证）",
          },
        ],
      };
    case "pty_start":
    case "pty_write":
    case "pty_resize":
    case "plugin:event|unlisten":
    case "plugin:event|emit":
    case "plugin:event|emit_to":
    case "plugin:opener|open_url":
      return null;
    case "plugin:event|listen":
      return 1;
    case "plugin:dialog|open":
      return null;
    default:
      console.warn("[dev-mock] unhandled command:", cmd);
      return null;
  }
}

export function installDevMock() {
  if ((window as any).__TAURI_INTERNALS__) return; // 真 Tauri 环境不接管
  const internals: any = {
    invoke: async (cmd: string, args?: any) => mockInvoke(cmd, args),
    transformCallback: (cb: (msg: any) => void) => {
      const id = cbSeq++;
      callbacks.set(id, cb);
      return id;
    },
    unregisterCallback: (id: number) => callbacks.delete(id),
    convertFileSrc: (path: string) => path,
    metadata: {
      currentWindow: { label: "main" },
      currentWebview: { label: "main" },
    },
  };
  (window as any).__TAURI_INTERNALS__ = internals;
  (window as any).__SHUHARI_WEB_MOCK__ = true;
  console.info("[dev-mock] 浏览器测试后端已启用");
}
