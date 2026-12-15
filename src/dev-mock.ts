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

const PYODIDE_VERSION = "0.26.4";
const PYODIDE_BASE = `https://cdn.jsdelivr.net/pyodide/v${PYODIDE_VERSION}/full/`;
let pyodidePromise: Promise<any> | null = null;

const PY_RUNNER = `
import json as _json, io as _io, os as _os, sys as _sys, contextlib as _contextlib, traceback as _traceback

def _shuhari_run(root, code_path):
    _os.chdir(root)
    if root not in _sys.path:
        _sys.path.insert(0, root)
    buf = _io.StringIO()
    err = ""
    try:
        with _contextlib.redirect_stdout(buf):
            with open(code_path, encoding="utf-8") as f:
                src = f.read()
            ns = {"__name__": "__main__", "__file__": code_path}
            exec(compile(src, code_path, "exec"), ns)
        rc = 0
    except BaseException:
        err = _traceback.format_exc()
        rc = 1
    return _json.dumps({"stdout": buf.getvalue(), "stderr": err, "code": rc})

def _shuhari_rmtree(p):
    import shutil
    shutil.rmtree(p, ignore_errors=True)
`;

/** 浏览器预览模式：懒加载 Pyodide（WebAssembly CPython + pandas）真实运行提交代码 */
function loadPyodideOnce(): Promise<any> {
  if (pyodidePromise) return pyodidePromise;
  pyodidePromise = new Promise((resolve, reject) => {
    const w = window as any;
    const start = () => {
      w.loadPyodide({ indexURL: PYODIDE_BASE })
        .then(async (py: any) => {
          await py.loadPackage("pandas");
          await py.runPythonAsync(PY_RUNNER);
          resolve(py);
        })
        .catch(reject);
    };
    if (typeof w.loadPyodide === "function") return start();
    const s = document.createElement("script");
    s.src = `${PYODIDE_BASE}pyodide.js`;
    s.onload = start;
    s.onerror = () => reject(new Error("Pyodide 脚本加载失败（需要联网访问 CDN）"));
    document.head.appendChild(s);
  });
  return pyodidePromise;
}

function parseCsvText(text: string): string[][] {
  const rows: string[][] = [];
  let row: string[] = [];
  let cur = "";
  let inQ = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (inQ) {
      if (ch === '"') {
        if (text[i + 1] === '"') { cur += '"'; i++; } else inQ = false;
      } else cur += ch;
    } else if (ch === '"') inQ = true;
    else if (ch === ",") { row.push(cur); cur = ""; }
    else if (ch === "\n") { row.push(cur); rows.push(row); row = []; cur = ""; }
    else if (ch === "\r") { /* skip */ }
    else cur += ch;
  }
  if (cur.length > 0 || row.length > 0) { row.push(cur); rows.push(row); }
  return rows
    .map((r) => r.map((c) => c.trim()))
    .filter((r) => r.length > 1 || (r.length === 1 && r[0] !== ""));
}

function checkCsvSpec(text: string, spec: any): string | null {
  const rows = parseCsvText(text.replace(/^\ufeff/, ""));
  if (!rows.length) return "CSV 为空";
  const header = rows[0];
  const cols: string[] = spec.columns ?? [];
  if (header.length !== cols.length || header.some((h, i) => h !== cols[i])) {
    return `列名不符：${header.join(",")}（应为 ${cols.join(",")}）`;
  }
  const data = rows.slice(1);
  const keyCols: string[] = spec.key_columns ?? [];
  const absTol = typeof spec.abs_tol === "number" ? spec.abs_tol : 1e-8;
  const expRows: any[] = spec.rows ?? [];
  const idx = new Map<string, number>();
  data.forEach((r, i) => {
    const key = keyCols.length ? keyCols.map((k) => r[cols.indexOf(k)]).join("|") : String(i);
    idx.set(key, i);
  });
  if (data.length !== expRows.length) return `行数 ${data.length} 与期望 ${expRows.length} 不符`;
  for (const er of expRows) {
    const key = keyCols.length ? keyCols.map((k) => String(er[k])).join("|") : "0";
    const ri = idx.get(key);
    if (ri === undefined) return `缺少期望分组 ${key}`;
    const row = data[ri];
    for (const col of cols) {
      const gi = cols.indexOf(col);
      const ev = er[col];
      if (typeof ev === "number") {
        const gv = Number(row[gi]);
        if (!Number.isFinite(gv) || Math.abs(gv - ev) > absTol) {
          return `${key} 的 ${col}=${row[gi]}，期望 ${ev}`;
        }
      } else if (ev !== undefined && row[gi] !== String(ev)) {
        return `${key} 的 ${col}=${row[gi]}，期望 ${ev}`;
      }
    }
  }
  return null;
}

async function runJudgePyodide(args: any): Promise<any[]> {
  const cases = Array.isArray(args.cases) ? args.cases : [];
  let py: any;
  try {
    py = await loadPyodideOnce();
  } catch (e) {
    return cases.map((c: any, i: number) => ({
      index: i,
      pass: true,
      status: "通过（Pyodide 未加载，模拟）",
      expected: c.expected_stdout || null,
      actual: "Pyodide 加载失败，回退到模拟结果：" + String(e).slice(0, 140),
      time_ms: 1,
    }));
  }
  const codeRel = relOf(String(args.codePath ?? ""));
  const code = fs()[codeRel] ?? "";
  const results: any[] = [];
  for (let ci = 0; ci < cases.length; ci++) {
    const c = cases[ci] ?? {};
    const started = performance.now();
    const root = `/tmp/shujudge_${Date.now()}_${ci}`;
    try {
      py.FS.mkdirTree(`${root}/mcm/pandas_kit/data`);
      for (const k of Object.keys(fs())) {
        if (!k.startsWith("mcm/pandas_kit/data/")) continue;
        const p = `${root}/${k}`;
        py.FS.writeFile(p, fs()[k], { encoding: "utf8" });
      }
      for (const a of c.input_assets ?? []) {
        if (!a?.path) continue;
        const p = `${root}/${String(a.path).replace(/^\/+/, "")}`;
        const dir = p.slice(0, p.lastIndexOf("/"));
        if (dir) py.FS.mkdirTree(dir);
        py.FS.writeFile(p, String(a.content ?? ""), { encoding: "utf8" });
      }
      const codePath = `${root}/__main__.py`;
      py.FS.writeFile(codePath, code, { encoding: "utf8" });
      let runRes: any = { code: 1, stdout: "", stderr: "" };
      try {
        const raw = await py.runPythonAsync(
          `_shuhari_run(${JSON.stringify(root)}, ${JSON.stringify(codePath)})`,
        );
        runRes = JSON.parse(String(raw));
      } catch (e) {
        runRes = { code: 1, stdout: "", stderr: String(e) };
      }
      let pass = false;
      let status = "运行错误";
      let expected: string | null = c.expected_stdout || null;
      let actual: string | null = runRes.stderr || runRes.stdout || "";
      if (runRes.code !== 0) {
        const lines = String(runRes.stderr).trim().split(/\r?\n/).filter(Boolean);
        actual = lines.slice(-1)[0] ?? "运行失败";
        status = "运行错误";
      } else {
        const norm = (s: string) => String(s).replace(/\r\n/g, "\n");
        const expOut = String(c.expected_stdout ?? "");
        let outOk = true;
        if (expOut) {
          outOk = c.match_mode === "exact"
            ? norm(runRes.stdout).trim() === norm(expOut).trim()
            : norm(runRes.stdout).includes(norm(expOut));
        }
        if (!outOk) {
          status = "答案错误";
          actual = runRes.stdout;
        } else if (c.expect_csv) {
          const p = `${root}/${String(c.expect_csv.path).replace(/^\/+/, "")}`;
          if (!py.FS.analyzePath(p).exists) {
            status = "产物不符";
            actual = `缺少产物 ${c.expect_csv.path}`;
          } else {
            const text = String(py.FS.readFile(p, { encoding: "utf8" }));
            const err = checkCsvSpec(text, c.expect_csv);
            if (err) { status = "产物不符"; actual = err; }
            else { pass = true; status = "通过"; actual = "产物校验通过（Pyodide 实跑）"; }
          }
        } else if (c.expect_file) {
          const p = `${root}/${String(c.expect_file.path).replace(/^\/+/, "")}`;
          if (!py.FS.analyzePath(p).exists) { status = "产物不符"; actual = `缺少产物 ${c.expect_file.path}`; }
          else { pass = true; status = "通过"; actual = "产物存在（Pyodide 实跑）"; }
        } else {
          pass = true; status = "通过"; actual = runRes.stdout;
        }
      }
      results.push({
        index: ci,
        pass,
        status,
        expected,
        actual,
        time_ms: Math.max(1, Math.round(performance.now() - started)),
      });
    } finally {
      try { await py.runPythonAsync(`_shuhari_rmtree(${JSON.stringify(root)})`); } catch { /* ignore */ }
    }
  }
  return results;
}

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
    case "judge":
      // 浏览器预览：懒加载 Pyodide 真实执行 Python（含 pandas），加载失败才回退模拟
      return runJudgePyodide(args);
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
