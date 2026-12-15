//! 便携模式：exe 同目录存在 `.portable` 标记文件时：
//! - 数据（SQLite）存 exe 同目录 Data/
//! - 默认工作区为 exe 同目录 workspace/
//! - 工具链优先用 exe 同目录 Runtime/（w64devkit、python），再退系统 PATH
//! 目标：整个文件夹拷到 U 盘即用，零残留。

use std::path::PathBuf;
use std::process::Command as StdCommand;

pub fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
}

pub fn is_portable() -> bool {
    exe_dir()
        .map(|d| d.join(".portable").exists())
        .unwrap_or(false)
}

pub fn data_dir() -> PathBuf {
    if is_portable() {
        if let Some(d) = exe_dir() {
            let data = d.join("Data");
            let _ = std::fs::create_dir_all(&data);
            return data;
        }
    }
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(appdata).join("com.learnplatform.app");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// 便携模式下优先使用的工具目录（仅保留存在的）
pub fn tool_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = exe_dir() {
        for rel in [
            "Runtime/w64devkit/bin",
            "Runtime/jdk/bin",
            "Runtime/go/bin",
            "Runtime/node",
            "Runtime/python",
            "Runtime/python/Scripts",
            "Runtime/bin",
        ] {
            let p = d.join(rel);
            if p.is_dir() {
                v.push(p);
            }
        }
    }
    v
}

/// 解析可执行文件：便携 Runtime 优先，然后系统 PATH
/// 返回可直接传给 Command::new 的字符串（要么是绝对路径，要么是命令名）
///
/// 注意：不再调用 `where.exe`。它在中文 Windows 上输出 GBK 字节，按 UTF-8 解码后
/// 路径会变成乱码（`C:\Users\迪芝` → `C:\Users\\u{FFFD}...`），启动进程就会报
/// `os error 3`（系统找不到指定的路径）——所有中文用户名机器都会中招。
/// 直接遍历 PATH 目录即可，既没有编码问题，也不会弹出控制台窗口。
pub fn find_tool(name: &str) -> Option<String> {
    let is_python = name == "python" || name == "python3";
    // python 需要特殊挑选：本机可能装了多个 python，有的没装 pandas
    if is_python {
        if let Some(py) = find_python() {
            return Some(py);
        }
    }
    let mut dirs = tool_dirs();
    dirs.extend(path_dirs());
    // 连可用 python 都找不到时也不能退回 Microsoft Store 占位符（运行会弹商店）
    find_in_dirs(name, &dirs, is_python).map(|p| p.to_string_lossy().to_string())
}

/// 系统 PATH 拆成目录列表（跳过空项）
pub fn path_dirs() -> Vec<PathBuf> {
    std::env::var_os("PATH")
        .map(|p| {
            std::env::split_paths(&p)
                .filter(|d| !d.as_os_str().is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Microsoft Store 的 `python.exe` 占位符：存在但不是真解释器，运行会打开商店
fn is_store_stub(path: &std::path::Path) -> bool {
    path.to_string_lossy()
        .to_lowercase()
        .contains("\\microsoft\\windowsapps\\")
}

/// 在给定目录里查找可执行文件（先查 name.exe，再查无扩展名）
pub fn find_in_dirs(name: &str, dirs: &[PathBuf], skip_store_stub: bool) -> Option<PathBuf> {
    let exe_name = if name.to_ascii_lowercase().ends_with(".exe") {
        name.to_string()
    } else {
        format!("{}.exe", name)
    };
    for d in dirs {
        for cand in [d.join(&exe_name), d.join(name)] {
            if cand.is_file() && !(skip_store_stub && is_store_stub(&cand)) {
                return Some(cand);
            }
        }
    }
    None
}

/// 所有可能的 python 解释器（便携 Runtime → PATH 顺序），跳过商店占位符
pub fn python_candidates() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = tool_dirs()
        .into_iter()
        .filter(|d| d.to_string_lossy().to_lowercase().contains("python"))
        .collect();
    dirs.extend(path_dirs());
    let mut out: Vec<PathBuf> = Vec::new();
    for d in dirs {
        for cand in [d.join("python.exe"), d.join("python3.exe")] {
            if cand.is_file() && !is_store_stub(&cand) && !out.contains(&cand) {
                out.push(cand);
            }
        }
    }
    out
}

/// 探测某个解释器是否能正常启动、是否带 pandas。返回 Some(has_pandas) 或 None（不可用）
fn probe_python(path: &std::path::Path) -> Option<bool> {
    const CODE: &str = "import sys\nprint('PY', sys.version_info[0], sys.version_info[1])\ntry:\n    import pandas\n    print('PANDAS', pandas.__version__)\nexcept Exception:\n    print('NOPANDAS')\n";
    let mut cmd = StdCommand::new(path);
    cmd.arg("-c").arg(CODE);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    if text.contains("PANDAS") {
        Some(true)
    } else if text.contains("NOPANDAS") || text.contains("PY ") {
        Some(false)
    } else {
        None
    }
}

/// 选一个可用的 python：优先能 `import pandas` 的那个，否则退回第一个能启动的
/// 结果缓存到进程结束（find_tool 被调用很多次，不能每次都探测）
pub fn find_python() -> Option<String> {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    let cell = CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cell.lock() {
        if let Some(v) = guard.as_ref() {
            return Some(v.clone());
        }
    }
    let mut fallback: Option<String> = None;
    let mut chosen: Option<String> = None;
    for cand in python_candidates() {
        match probe_python(&cand) {
            Some(true) => {
                chosen = Some(cand.to_string_lossy().to_string());
                break;
            }
            Some(false) => {
                if fallback.is_none() {
                    fallback = Some(cand.to_string_lossy().to_string());
                }
            }
            None => {}
        }
    }
    let result = chosen.or(fallback);
    if let Ok(mut guard) = cell.lock() {
        *guard = result.clone();
    }
    result
}

/// 给子进程用的 PATH：探测到的 python 目录 + 便携工具目录前置，保证 DLL 和 `import pandas` 都能被找到
pub fn path_with_tools() -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(py) = find_python() {
        if let Some(dir) = std::path::Path::new(&py).parent() {
            parts.push(dir.to_string_lossy().to_string());
        }
    }
    parts.extend(
        tool_dirs()
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect::<Vec<_>>(),
    );
    if let Ok(path) = std::env::var("PATH") {
        parts.push(path);
    }
    parts.join(";")
}

/// 默认工作区：便携模式落在 exe 同目录 workspace/，否则用户目录 learn-workspace
pub fn default_workspace() -> PathBuf {
    if is_portable() {
        if let Some(d) = exe_dir() {
            let ws = d.join("workspace");
            let _ = std::fs::create_dir_all(&ws);
            return ws;
        }
    }
    let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:/".into());
    let ws = PathBuf::from(home).join("learn-workspace");
    let _ = std::fs::create_dir_all(&ws);
    // 首次使用：工作区为空时，从 exe 同目录 workspace-template/ 播种（开源仓库自带模板）
    if std::fs::read_dir(&ws).map(|mut r| r.next().is_none()).unwrap_or(false) {
        if let Some(d) = exe_dir() {
            let tpl = d.join("workspace-template");
            if tpl.is_dir() {
                copy_dir(&tpl, &ws);
            }
        }
    }
    ws
}

/// 递归复制目录（种子模板用，隐藏文件跳过）
fn copy_dir(src: &std::path::Path, dst: &std::path::Path) {
    let _ = std::fs::create_dir_all(dst);
    if let Ok(entries) = std::fs::read_dir(src) {
        for e in entries.flatten() {
            let name = e.file_name();
            if name.to_string_lossy().starts_with('.') {
                continue;
            }
            let p = e.path();
            let target = dst.join(&name);
            if p.is_dir() {
                copy_dir(&p, &target);
            } else {
                let _ = std::fs::copy(&p, &target);
            }
        }
    }
}

/// 前端启动时读取：是否便携、数据目录、默认工作区
#[tauri::command]
pub fn app_info() -> serde_json::Value {
    serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "portable": is_portable(),
        "exeDir": exe_dir().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
        "dataDir": data_dir().to_string_lossy().to_string(),
        "defaultWorkspace": default_workspace().to_string_lossy().to_string(),
        "toolDirs": tool_dirs().iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>(),
        "python": find_python(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_in_dirs_handles_non_ascii_paths() {
        let root = std::env::temp_dir().join(format!("shuhari_portable_test_{}", std::process::id()));
        let dir = root.join("中文 路径");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("demo.exe"), b"x").unwrap();
        let found = find_in_dirs("demo", &[dir.clone()], false).expect("应找到");
        assert_eq!(found, dir.join("demo.exe"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn find_in_dirs_skips_store_stub() {
        let root = std::env::temp_dir().join(format!("shuhari_stub_test_{}", std::process::id()));
        let stub = root.join("Microsoft").join("WindowsApps");
        let good = root.join("good");
        std::fs::create_dir_all(&stub).unwrap();
        std::fs::create_dir_all(&good).unwrap();
        std::fs::write(stub.join("python.exe"), b"stub").unwrap();
        std::fs::write(good.join("python.exe"), b"py").unwrap();
        let found = find_in_dirs("python", &[stub.clone(), good.clone()], true).unwrap();
        assert_eq!(found, good.join("python.exe"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
