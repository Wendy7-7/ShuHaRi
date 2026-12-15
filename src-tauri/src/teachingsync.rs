//! 把新版教学材料同步到已有工作区。
//!
//! 只覆盖教学材料（`mcm/**` 与 `bank/py-mcm-*.json` / `bank/mpl-*.json`），
//! 不碰用户的练习代码、自建题目和数据；被覆盖的旧文件先备份到
//! `<workspace>/.shuhari_backup_<时间戳>/`，可随时找回。

use std::path::{Path, PathBuf};

/// 判断相对路径是否属于可同步的教学材料
pub fn is_teaching_material(rel: &str) -> bool {
    let rel = rel.replace('\\', "/");
    if rel.starts_with("mcm/") {
        return true;
    }
    if let Some(name) = rel.strip_prefix("bank/") {
        if !name.contains('/') {
            return name.starts_with("py-mcm-") || name.starts_with("mpl-");
        }
    }
    false
}

/// 找到随程序分发的教学材料目录：
/// 便携版 zip 里是 exe 同目录 `workspace/`；非便携版优先 `workspace-template/`。
pub fn template_dir() -> Option<PathBuf> {
    let exe = crate::portable::exe_dir()?;
    for name in ["workspace-template", "workspace"] {
        let cand = exe.join(name);
        if cand.join("mcm").is_dir() {
            return Some(cand);
        }
    }
    None
}

/// 符号链接 / Windows 重解析点（junction 等）：扫描教学材料时一律不跟随，避免越界写入或循环
fn is_link_or_reparse(entry: &std::fs::DirEntry) -> bool {
    let Ok(md) = std::fs::symlink_metadata(entry.path()) else { return false; };
    if md.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if md.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    false
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, String)>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("读取目录失败 {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        if is_link_or_reparse(&entry) {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out)?;
        } else if path.is_file() {
            if let Ok(rel) = path.strip_prefix(root) {
                let rel = rel.to_string_lossy().replace('\\', "/");
                if is_teaching_material(&rel) {
                    out.push((path, rel));
                }
            }
        }
    }
    Ok(())
}

/// 返回 (更新数, 相同跳过数)；内容相同的文件不重写，被覆盖的旧文件备份到 backup_dir
pub fn sync_from(src_root: &Path, workspace: &Path, backup_root: &Path) -> Result<(usize, usize), String> {
    let mut files = Vec::new();
    collect_files(src_root, src_root, &mut files)?;
    let mut updated = 0usize;
    let mut skipped = 0usize;
    for (src, rel) in files {
        let dst = workspace.join(&rel);
        let src_bytes = std::fs::read(&src).map_err(|e| format!("读取失败 {}: {e}", src.display()))?;
        if dst.is_file() {
            if let Ok(existing) = std::fs::read(&dst) {
                if existing == src_bytes {
                    skipped += 1;
                    continue;
                }
            }
            // 覆盖前备份旧版本
            let backup = backup_root.join(&rel);
            if let Some(parent) = backup.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::copy(&dst, &backup).map_err(|e| format!("备份失败 {}: {e}", dst.display()))?;
        }
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::copy(&src, &dst).map_err(|e| format!("写入失败 {}: {e}", dst.display()))?;
        updated += 1;
    }
    Ok((updated, skipped))
}

/// 从同步前备份目录恢复教学材料（回退）。返回恢复的文件数。
pub fn restore_from_backup(backup_root: &Path, workspace: &Path) -> Result<usize, String> {
    if !backup_root.is_dir() {
        return Err("备份目录不存在".into());
    }
    let mut files = Vec::new();
    collect_files(backup_root, backup_root, &mut files)?;
    let mut restored = 0usize;
    for (src, rel) in files {
        let dst = workspace.join(&rel);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::copy(&src, &dst).map_err(|e| format!("恢复失败 {}: {e}", dst.display()))?;
        restored += 1;
    }
    Ok(restored)
}

#[tauri::command]
pub fn sync_teaching_materials(workspace: String) -> Result<serde_json::Value, String> {
    let ws = PathBuf::from(workspace.trim());
    if !ws.is_dir() {
        return Err("工作区不存在".into());
    }
    let src = template_dir().ok_or_else(|| "未找到随程序分发的教学材料目录（workspace-template 或 workspace）".to_string())?;
    // 源目录就是工作区本身时不需要同步
    if let (Ok(a), Ok(b)) = (std::fs::canonicalize(&src), std::fs::canonicalize(&ws)) {
        if a == b {
            return Ok(serde_json::json!({ "updated": 0, "skipped": 0, "backup": "", "same": true }));
        }
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup = ws.join(format!(".shuhari_backup_{ts}"));
    let (updated, skipped) = sync_from(&src, &ws, &backup)?;
    let backup_str = if updated > 0 { backup.to_string_lossy().to_string() } else { String::new() };
    if updated == 0 {
        let _ = std::fs::remove_dir_all(&backup);
    }
    Ok(serde_json::json!({ "updated": updated, "skipped": skipped, "backup": backup_str }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn teaching_material_whitelist() {
        assert!(is_teaching_material("mcm/pandas_kit/README.md"));
        assert!(is_teaching_material("mcm\\pandas_course.json"));
        assert!(is_teaching_material("bank/py-mcm-11.json"));
        assert!(is_teaching_material("bank/mpl-01.json"));
        assert!(!is_teaching_material("bank/c-001.json"));
        assert!(!is_teaching_material("practice/py-mcm-01.py"));
        assert!(!is_teaching_material("README.md"));
        assert!(!is_teaching_material("mcm_backup/x.md"));
    }

    #[test]
    fn sync_updates_changed_files_and_backs_up_old() {
        let root = std::env::temp_dir().join(format!("shuhari_sync_test_{}", std::process::id()));
        let src = root.join("src");
        let ws = root.join("ws");
        let backup = root.join("bak");
        std::fs::create_dir_all(src.join("mcm/pandas_kit")).unwrap();
        std::fs::create_dir_all(src.join("bank")).unwrap();
        std::fs::create_dir_all(ws.join("mcm/pandas_kit")).unwrap();
        std::fs::create_dir_all(ws.join("practice")).unwrap();
        std::fs::write(src.join("mcm/pandas_kit/a.md"), "new").unwrap();
        std::fs::write(src.join("bank/py-mcm-01.json"), "{}").unwrap();
        std::fs::write(src.join("bank/c-001.json"), "should-not-copy").unwrap();
        std::fs::write(ws.join("mcm/pandas_kit/a.md"), "old").unwrap();
        std::fs::write(ws.join("practice/py-mcm-01.py"), "keep").unwrap();

        let (updated, skipped) = sync_from(&src, &ws, &backup).unwrap();
        assert_eq!(updated, 2);
        assert_eq!(skipped, 0);
        assert_eq!(std::fs::read_to_string(ws.join("mcm/pandas_kit/a.md")).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(backup.join("mcm/pandas_kit/a.md")).unwrap(), "old");
        assert!(ws.join("bank/py-mcm-01.json").is_file());
        assert!(!ws.join("bank/c-001.json").exists());
        assert_eq!(std::fs::read_to_string(ws.join("practice/py-mcm-01.py")).unwrap(), "keep");

        // 再同步一次：内容相同，全部跳过
        let (updated2, skipped2) = sync_from(&src, &ws, &backup).unwrap();
        assert_eq!(updated2, 0);
        assert_eq!(skipped2, 2);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn restore_backup_rolls_back_changes() {
        let root = std::env::temp_dir().join(format!("shuhari_restore_test_{}", std::process::id()));
        let src = root.join("src");
        let ws = root.join("ws");
        let backup = root.join("bak");
        std::fs::create_dir_all(src.join("mcm/pandas_kit")).unwrap();
        std::fs::create_dir_all(ws.join("mcm/pandas_kit")).unwrap();
        std::fs::write(src.join("mcm/pandas_kit/a.md"), "new").unwrap();
        std::fs::write(ws.join("mcm/pandas_kit/a.md"), "old").unwrap();
        sync_from(&src, &ws, &backup).unwrap();
        assert_eq!(std::fs::read_to_string(ws.join("mcm/pandas_kit/a.md")).unwrap(), "new");
        std::fs::write(ws.join("mcm/pandas_kit/a.md"), "edited-after-sync").unwrap();
        let n = restore_from_backup(&backup, &ws).unwrap();
        assert_eq!(n, 1);
        assert_eq!(std::fs::read_to_string(ws.join("mcm/pandas_kit/a.md")).unwrap(), "old");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn sync_reports_error_when_target_cannot_be_written() {
        let root = std::env::temp_dir().join(format!("shuhari_syncfail_test_{}", std::process::id()));
        let src = root.join("src");
        let ws = root.join("ws");
        let backup = root.join("bak");
        std::fs::create_dir_all(src.join("mcm/pandas_kit")).unwrap();
        std::fs::create_dir_all(ws.join("mcm/pandas_kit/a.md")).unwrap(); // 目标路径被目录占用，拷贝必失败
        std::fs::write(src.join("mcm/pandas_kit/a.md"), "new").unwrap();
        let res = sync_from(&src, &ws, &backup);
        assert!(res.is_err(), "写入失败时应返回 Err 而不是 panic 或静默成功");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    #[test]
    fn collect_files_skips_junction_and_never_follows_outside() {
        let root = std::env::temp_dir().join(format!("shuhari_junction_test_{}", std::process::id()));
        let src = root.join("src");
        let outside = root.join("outside");
        std::fs::create_dir_all(src.join("mcm/pandas_kit")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(src.join("mcm/pandas_kit/ok.md"), "ok").unwrap();
        std::fs::write(outside.join("evil.md"), "evil").unwrap();
        let link = src.join("mcm/linked");
        let status = std::process::Command::new("cmd")
            .args([
                "/C",
                "mklink",
                "/J",
                link.to_str().unwrap(),
                outside.to_str().unwrap(),
            ])
            .status();
        // 无权限创建 junction 时跳过（不视为失败）；创建成功则必须不跟随
        if !matches!(status, Ok(s) if s.success()) || !link.exists() {
            let _ = std::fs::remove_dir_all(&root);
            return;
        }
        let mut files = Vec::new();
        collect_files(&src, &src, &mut files).unwrap();
        let rels: Vec<String> = files.iter().map(|(_, r)| r.clone()).collect();
        assert!(rels.iter().any(|r| r == "mcm/pandas_kit/ok.md"), "rels={rels:?}");
        assert!(!rels.iter().any(|r| r.contains("evil")), "junction 被跟随：{rels:?}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
