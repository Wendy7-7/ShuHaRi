//! 综合验收交付物自检（P3）：
//! 1) 必需产物存在且结构可验证（pipeline.py / cleaned.csv / summary.csv / data_notes.md）
//! 2) 原始数据未被修改（与课程元数据里的 SHA-256 对比，行尾按 LF 归一）
//! 3) 默认口径的 summary.csv 数值与参考结果一致（容差 0.01）
//! 4) 结构化策略配置（submission/policy.json）：默认口径自动校验；未接入自动分支的
//!    合理策略标为「待人工复核」，不判学员答错
//! 5) 质量建议（命名/说明完整性等）不阻断通过
//! 只做确定性分级，不给总分。

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

const SUMMARY_COLUMNS: [&str; 4] = ["school", "avg_score", "valid_n", "total_n"];
/// 默认策略 keep + denominator=valid：缺失/缺考保留在总行数里，不计入有效分数
const EXPECTED_KEEP: [(&str, f64, i64, i64); 4] = [
    ("HIT", 79.25, 4, 4),
    ("NUAA", 77.0, 1, 2),
    ("SJTU", 83.67, 3, 4),
    ("XJTLU", 82.4, 5, 5),
];
/// drop 策略：Score 缺失的整行在分组前删除（NUAA/SJTU 的 total_n 各少 1）
const EXPECTED_DROP: [(&str, f64, i64, i64); 4] = [
    ("HIT", 79.25, 4, 4),
    ("NUAA", 77.0, 1, 1),
    ("SJTU", 83.67, 3, 3),
    ("XJTLU", 82.4, 5, 5),
];
/// impute + group_median + denominator=total：按校有效分数中位数填补缺失，
/// avg 以组内全部行（含填补）为分母；valid_n 仍只计原始有效分数（填补不算真实观测）
const EXPECTED_IMPUTE_MEDIAN: [(&str, f64, i64, i64); 4] = [
    ("HIT", 79.25, 4, 4),
    ("NUAA", 77.0, 1, 2),
    ("SJTU", 84.75, 3, 4),
    ("XJTLU", 82.4, 5, 5),
];
/// impute + group_mean + denominator=total：均值填补（SJTU 83.67）
const EXPECTED_IMPUTE_MEAN: [(&str, f64, i64, i64); 4] = [
    ("HIT", 79.25, 4, 4),
    ("NUAA", 77.0, 1, 2),
    ("SJTU", 83.67, 3, 4),
    ("XJTLU", 82.4, 5, 5),
];
const TOL: f64 = 0.011;

#[derive(Clone, Copy, Debug, PartialEq)]
enum PolicyKind {
    Keep,
    Drop,
    ImputeMedian,
    ImputeMean,
    Unsupported,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Issue {
    pub code: String,
    pub message: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct AcceptanceReport {
    pub passed: bool,
    pub blocking: Vec<Issue>,
    pub review: Vec<Issue>,
    pub suggestions: Vec<Issue>,
}

fn issue(code: &str, message: impl Into<String>) -> Issue {
    Issue { code: code.to_string(), message: message.into() }
}

/// 行尾 CRLF→LF 归一后求 SHA-256（与 scripts/test-course-consistency.py 口径一致）
fn sha256_lf(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    let mut norm = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' && i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
            i += 1;
            continue;
        }
        norm.push(bytes[i]);
        i += 1;
    }
    Some(format!("{:x}", Sha256::digest(&norm)))
}

fn expected_level1_sha(meta: &Path) -> Option<String> {
    let raw = std::fs::read_to_string(meta).ok()?;
    let v: serde_json::Value = serde_json::from_str(&raw).ok()?;
    v.get("datasets")?
        .as_array()?
        .iter()
        .find(|d| d.get("id").and_then(|x| x.as_str()) == Some("level1"))?
        .get("sha256")?
        .as_str()
        .map(|s| s.to_string())
}

/// 统计 data_notes.md 里的结论条目：以 "- "/"* "/"1."/"2."/"①" 等开头的行
fn count_conclusions(md: &str) -> usize {
    md.lines()
        .map(|l| l.trim_start())
        .filter(|l| {
            l.starts_with("- ")
                || l.starts_with("* ")
                || l.starts_with("• ")
                || l.starts_with("①")
                || l.starts_with("②")
                || l.starts_with("③")
                || (l.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
                    && (l.contains(". ") || l.contains("、")))
        })
        .count()
}

fn check_summary_csv(
    path: &Path,
    expected: Option<&[(&str, f64, i64, i64)]>,
    blocking: &mut Vec<Issue>,
) {
    let mut rdr = match csv::Reader::from_path(path) {
        Ok(r) => r,
        Err(e) => {
            blocking.push(issue("summary_unreadable", format!("summary.csv 无法解析：{e}")));
            return;
        }
    };
    let headers: Vec<String> = match rdr.headers() {
        Ok(h) => h.iter().map(|s| s.trim().to_string()).collect(),
        Err(e) => {
            blocking.push(issue("summary_unreadable", format!("summary.csv 表头无法解析：{e}")));
            return;
        }
    };
    if headers.len() != SUMMARY_COLUMNS.len()
        || headers.iter().zip(SUMMARY_COLUMNS.iter()).any(|(a, b)| a != b)
    {
        blocking.push(issue(
            "summary_columns",
            format!(
                "summary.csv 列名应为 {}（当前 {}）",
                SUMMARY_COLUMNS.join(","),
                headers.join(",")
            ),
        ));
        return;
    }
    let mut got: BTreeMap<String, (f64, i64, i64)> = BTreeMap::new();
    for rec in rdr.records() {
        let rec = match rec {
            Ok(r) => r,
            Err(e) => {
                blocking.push(issue("summary_unreadable", format!("summary.csv 读取失败：{e}")));
                return;
            }
        };
        let school = rec.get(0).unwrap_or("").trim().to_string();
        let parse = || -> Option<(f64, i64, i64)> {
            let avg: f64 = rec.get(1)?.trim().parse().ok()?;
            let vn: i64 = rec.get(2)?.trim().parse().ok()?;
            let tn: i64 = rec.get(3)?.trim().parse().ok()?;
            Some((avg, vn, tn))
        };
        match parse() {
            Some(v) => {
                if got.insert(school.clone(), v).is_some() {
                    blocking.push(issue("summary_duplicate", format!("summary.csv 中 {school} 出现多行")));
                }
            }
            None => {
                blocking.push(issue(
                    "summary_numeric",
                    format!("summary.csv 的 {school} 行含非数值或缺失值"),
                ));
                return;
            }
        }
    }
    let Some(expected) = expected else {
        // 策略未接入自动校验：只验结构（列名/可解析/数值格式/无重复分组），数值留给人工复核
        return;
    };
    let expected_names: Vec<&str> = expected.iter().map(|e| e.0).collect();
    for (name, avg, vn, tn) in expected.iter() {
        match got.get(*name) {
            None => blocking.push(issue("summary_missing_row", format!("summary.csv 缺少分组 {name}"))),
            Some((ga, gv, gt)) => {
                if (ga - avg).abs() > TOL {
                    blocking.push(issue(
                        "summary_wrong_value",
                        format!("{name} 的 avg_score 为 {ga}，期望 {avg}（容差 0.01）"),
                    ));
                }
                if gv != vn || gt != tn {
                    blocking.push(issue(
                        "summary_wrong_value",
                        format!("{name} 的 valid_n/total_n 为 {gv}/{gt}，期望 {vn}/{tn}"),
                    ));
                }
            }
        }
    }
    for name in got.keys() {
        if !expected_names.contains(&name.as_str()) {
            blocking.push(issue("summary_extra_row", format!("summary.csv 出现期望外的分组 {name}")));
        }
    }
}

fn read_policy(submission: &Path, review: &mut Vec<Issue>) -> PolicyKind {
    let p = submission.join("policy.json");
    if !p.is_file() {
        review.push(issue(
            "policy_missing",
            "未找到 submission/policy.json：无法确认缺失值/分母口径，需人工复核（不判错）",
        ));
        return PolicyKind::Unsupported;
    }
    let raw = match std::fs::read_to_string(&p) {
        Ok(s) => s,
        Err(e) => {
            review.push(issue("policy_unreadable", format!("policy.json 读取失败：{e}，需人工复核")));
            return PolicyKind::Unsupported;
        }
    };
    let v: serde_json::Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(_) => {
            review.push(issue("policy_invalid", "policy.json 不是合法 JSON，需人工复核（不判错）"));
            return PolicyKind::Unsupported;
        }
    };
    let missing = v.get("missing").and_then(|x| x.as_str()).unwrap_or("");
    let denominator = v.get("denominator").and_then(|x| x.as_str()).unwrap_or("");
    let method = v.get("impute_method").and_then(|x| x.as_str()).unwrap_or("");
    if missing.is_empty() || denominator.is_empty() {
        review.push(issue(
            "policy_incomplete",
            "policy.json 缺少 missing / denominator 字段，口径待人工复核",
        ));
        return PolicyKind::Unsupported;
    }
    match (missing, denominator, method) {
        ("keep", "valid", _) => PolicyKind::Keep,
        ("drop", "valid", _) => PolicyKind::Drop,
        ("impute", "total", "group_median") => PolicyKind::ImputeMedian,
        ("impute", "total", "group_mean") => PolicyKind::ImputeMean,
        ("impute", _, m) if m != "group_median" && m != "group_mean" && m != "" => {
            review.push(issue(
                "policy_unsupported",
                format!(
                    "impute_method={m} 暂未接入自动校验（支持 group_median / group_mean），待人工复核（不判错）"
                ),
            ));
            PolicyKind::Unsupported
        }
        _ => {
            review.push(issue(
                "policy_unsupported",
                format!(
                    "策略 missing={missing} / denominator={denominator} {} 暂未接入自动校验分支，待人工复核（不判错）",
                    if method.is_empty() { String::new() } else { format!("/ impute_method={method}") }
                ),
            ));
            PolicyKind::Unsupported
        }
    }
}

/// 纯逻辑入口：便于单元测试（meta/dataset 可传 None 跳过原始数据哈希校验）
pub fn check_submission(meta: Option<&Path>, dataset: Option<&Path>, submission: &Path) -> AcceptanceReport {
    let mut blocking = Vec::new();
    let mut review = Vec::new();
    let mut suggestions = Vec::new();

    // 1) 原始数据完整性
    match (meta, dataset) {
        (Some(m), Some(d)) if m.is_file() && d.is_file() => {
            match (expected_level1_sha(m), sha256_lf(d)) {
                (Some(want), Some(actual)) => {
                    if want != actual {
                        blocking.push(issue(
                            "raw_data_modified",
                            "原始数据 level1_contest_raw.csv 被修改（哈希与课程元数据不一致）",
                        ));
                    }
                }
                _ => review.push(issue(
                    "raw_data_unverified",
                    "无法读取课程元数据或原始数据哈希，原始数据完整性待人工复核",
                )),
            }
        }
        _ => review.push(issue(
            "raw_data_unverified",
            "未找到课程元数据或原始数据文件，原始数据完整性待人工复核",
        )),
    }

    // 2) pipeline.py
    let pipeline = submission.join("pipeline.py");
    if !pipeline.is_file() {
        blocking.push(issue("deliverable_missing", "缺少必需交付物 submission/pipeline.py"));
    } else {
        let txt = std::fs::read_to_string(&pipeline).unwrap_or_default();
        if !txt.trim().is_empty() && !txt.contains("to_csv") {
            suggestions.push(issue(
                "pipeline_style",
                "pipeline.py 里没有看到 to_csv：确认 cleaned.csv / summary.csv 确实由脚本生成",
            ));
        }
    }

    // 3) cleaned.csv
    let cleaned = submission.join("cleaned.csv");
    if !cleaned.is_file() {
        blocking.push(issue("deliverable_missing", "缺少必需交付物 submission/cleaned.csv"));
    } else {
        match csv::Reader::from_path(&cleaned) {
            Ok(mut r) => {
                let hlen = r.headers().map(|h| h.len()).unwrap_or(0);
                let rows = r.records().filter(|x| x.is_ok()).count();
                if hlen < 2 {
                    blocking.push(issue("cleaned_empty", "cleaned.csv 缺少表头或列数不足"));
                } else if rows == 0 {
                    blocking.push(issue("cleaned_empty", "cleaned.csv 没有数据行（只有表头不算交付）"));
                }
            }
            Err(e) => blocking.push(issue("cleaned_unreadable", format!("cleaned.csv 无法解析：{e}"))),
        }
    }

    // 4) 策略配置（决定 summary 的期望口径；不支持的策略转为待复核）
    let policy = read_policy(submission, &mut review);
    let expected: Option<&[(&str, f64, i64, i64)]> = match policy {
        PolicyKind::Keep => Some(&EXPECTED_KEEP),
        PolicyKind::Drop => Some(&EXPECTED_DROP),
        PolicyKind::ImputeMedian => Some(&EXPECTED_IMPUTE_MEDIAN),
        PolicyKind::ImputeMean => Some(&EXPECTED_IMPUTE_MEAN),
        PolicyKind::Unsupported => None,
    };

    // 5) summary.csv
    let summary = submission.join("summary.csv");
    if !summary.is_file() {
        blocking.push(issue("deliverable_missing", "缺少必需交付物 submission/summary.csv"));
    } else {
        check_summary_csv(&summary, expected, &mut blocking);
    }

    // 5) data_notes.md
    let notes = submission.join("data_notes.md");
    if !notes.is_file() {
        blocking.push(issue("deliverable_missing", "缺少必需交付物 submission/data_notes.md"));
    } else {
        let txt = std::fs::read_to_string(&notes).unwrap_or_default();
        let n = count_conclusions(&txt);
        if n < 3 {
            blocking.push(issue(
                "conclusions_missing",
                format!("data_notes.md 只找到 {n} 条结论条目（要求 ≥3 条有数据支持的中文结论）"),
            ));
        }
        if !txt.contains("缺失") {
            suggestions.push(issue(
                "notes_completeness",
                "data_notes.md 建议写清缺失值口径、填补数量与行数变化（当前未见『缺失』说明）",
            ));
        }
    }

    // 6) 质量建议：迁移性未自动验证
    suggestions.push(issue(
        "migration_not_checked",
        "本检查只验证原数据交付物；请用同结构新数据重跑 pipeline.py 确认迁移性（未自动验证）",
    ));

    AcceptanceReport {
        passed: blocking.is_empty() && review.is_empty(),
        blocking,
        review,
        suggestions,
    }
}

#[tauri::command]
pub fn acceptance_check(workspace: String) -> Result<AcceptanceReport, String> {
    let ws = std::path::PathBuf::from(workspace.trim());
    if !ws.is_dir() {
        return Err("工作区不存在".into());
    }
    let meta = ws.join("mcm/pandas_course_meta.json");
    let dataset = ws.join("mcm/pandas_kit/data/level1_contest_raw.csv");
    let submission = ws.join("submission");
    Ok(check_submission(Some(&meta), Some(&dataset), &submission))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_good_submission(dir: &Path) {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("pipeline.py"), "import pandas as pd\ndf.to_csv('cleaned.csv')\n").unwrap();
        std::fs::write(dir.join("cleaned.csv"), "team_id,school,year,score\nT13,XJTLU,2026,95\n").unwrap();
        std::fs::write(
            dir.join("summary.csv"),
            "school,avg_score,valid_n,total_n\nHIT,79.25,4,4\nNUAA,77.0,1,2\nSJTU,83.67,3,4\nXJTLU,82.4,5,5\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("data_notes.md"),
            "# 数据说明\n\n缺失口径：缺考记缺失，不填均值。\n\n- 结论1：HIT 平均 79.25 分（4 个有效样本）。\n- 结论2：NUAA 仅 1 个有效分数，均值不稳。\n- 结论3：XJTLU 有效样本 5 个，均值 82.4。\n",
        )
        .unwrap();
        std::fs::write(dir.join("policy.json"), "{\"missing\":\"keep\",\"denominator\":\"valid\"}").unwrap();
    }

    #[test]
    fn good_submission_passes() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_ok_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        let rep = check_submission(None, None, &sub);
        assert!(rep.blocking.is_empty(), "blocking: {:?}", rep.blocking);
        // meta 缺失会产生 raw_data_unverified 待复核，所以这里 passed 应为 false，但无阻断项
        assert!(rep.review.iter().any(|i| i.code == "raw_data_unverified"));
        assert!(!rep.passed);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_files_and_wrong_numbers_are_blocking() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_bad_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        std::fs::remove_file(sub.join("cleaned.csv")).unwrap();
        std::fs::write(
            sub.join("summary.csv"),
            "school,avg_score,valid_n,total_n\nHIT,79.5,4,4\nNUAA,77.0,1,2\nSJTU,83.67,3,4\nXJTLU,82.4,5,5\n",
        )
        .unwrap();
        std::fs::write(sub.join("data_notes.md"), "# 说明\n只有一句话。\n").unwrap();
        let rep = check_submission(None, None, &sub);
        let codes: Vec<&str> = rep.blocking.iter().map(|i| i.code.as_str()).collect();
        assert!(codes.contains(&"deliverable_missing"));
        assert!(codes.contains(&"summary_wrong_value"));
        assert!(codes.contains(&"conclusions_missing"));
        assert!(!rep.passed);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn unsupported_policy_is_review_not_blocking() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_policy_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        std::fs::write(sub.join("policy.json"), "{\"missing\":\"impute\",\"denominator\":\"valid\"}").unwrap();
        let rep = check_submission(None, None, &sub);
        assert!(rep.blocking.is_empty(), "blocking: {:?}", rep.blocking);
        assert!(rep.review.iter().any(|i| i.code == "policy_unsupported"));
        assert!(!rep.passed);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn good_submission_passes_with_matching_assets() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_full_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        let ds = root.join("level1.csv");
        let meta = root.join("pandas_course_meta.json");
        std::fs::write(&ds, "Team ID,School\nT01,XJTLU\n").unwrap();
        let good = sha256_lf(&ds).unwrap();
        std::fs::write(
            &meta,
            format!("{{\"datasets\":[{{\"id\":\"level1\",\"sha256\":\"{good}\"}}]}}"),
        )
        .unwrap();
        let rep = check_submission(Some(&meta), Some(&ds), &sub);
        assert!(rep.blocking.is_empty(), "blocking: {:?}", rep.blocking);
        assert!(rep.review.is_empty(), "review: {:?}", rep.review);
        assert!(rep.passed);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn drop_policy_has_its_own_validation_branch() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_drop_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        std::fs::write(sub.join("policy.json"), "{\"missing\":\"drop\",\"denominator\":\"valid\"}").unwrap();
        // drop 口径：NUAA total_n=1、SJTU total_n=3
        std::fs::write(
            sub.join("summary.csv"),
            "school,avg_score,valid_n,total_n\nHIT,79.25,4,4\nNUAA,77.0,1,1\nSJTU,83.67,3,3\nXJTLU,82.4,5,5\n",
        )
        .unwrap();
        let rep = check_submission(None, None, &sub);
        assert!(rep.blocking.is_empty(), "drop expected blocking empty: {:?}", rep.blocking);
        assert!(!rep.review.iter().any(|i| i.code == "policy_unsupported"));

        // 用 keep 口径（NUAA 2、SJTU 4）配 drop 策略 → 阻断
        std::fs::write(
            sub.join("summary.csv"),
            "school,avg_score,valid_n,total_n\nHIT,79.25,4,4\nNUAA,77.0,1,2\nSJTU,83.67,3,4\nXJTLU,82.4,5,5\n",
        )
        .unwrap();
        let rep2 = check_submission(None, None, &sub);
        assert!(rep2.blocking.iter().any(|i| i.code == "summary_wrong_value"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn total_denominator_is_review_not_blocking() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_den_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        std::fs::write(sub.join("policy.json"), "{\"missing\":\"keep\",\"denominator\":\"total\"}").unwrap();
        let rep = check_submission(None, None, &sub);
        assert!(rep.blocking.is_empty(), "blocking: {:?}", rep.blocking);
        assert!(rep.review.iter().any(|i| i.code == "policy_unsupported"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn missing_policy_is_review_not_blocking() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_nopolicy_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        std::fs::remove_file(sub.join("policy.json")).unwrap();
        let rep = check_submission(None, None, &sub);
        assert!(rep.blocking.is_empty());
        assert!(rep.review.iter().any(|i| i.code == "policy_missing"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn modified_raw_data_is_blocking() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_hash_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        let meta = root.join("pandas_course_meta.json");
        let ds = root.join("level1.csv");
        std::fs::write(&ds, "Team ID,School\nT01,XJTLU\n").unwrap();
        std::fs::write(
            &meta,
            "{\"datasets\":[{\"id\":\"level1\",\"sha256\":\"0000000000000000000000000000000000000000000000000000000000000000\"}]}",
        )
        .unwrap();
        let rep = check_submission(Some(&meta), Some(&ds), &sub);
        assert!(rep.blocking.iter().any(|i| i.code == "raw_data_modified"));
        assert!(!rep.passed);

        // 把 meta 的 hash 换成实际归一化 hash 后应不再阻断
        let good = sha256_lf(&ds).unwrap();
        std::fs::write(
            &meta,
            format!("{{\"datasets\":[{{\"id\":\"level1\",\"sha256\":\"{good}\"}}]}}"),
        )
        .unwrap();
        let rep2 = check_submission(Some(&meta), Some(&ds), &sub);
        assert!(!rep2.blocking.iter().any(|i| i.code == "raw_data_modified"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn impute_group_median_has_its_own_branch() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_impmed_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        std::fs::write(
            sub.join("policy.json"),
            "{\"missing\":\"impute\",\"impute_method\":\"group_median\",\"denominator\":\"total\"}",
        )
        .unwrap();
        // SJTU 中位数填补后期望 84.75/3/4；valid_n 仍为原始有效数 3
        std::fs::write(
            sub.join("summary.csv"),
            "school,avg_score,valid_n,total_n\nHIT,79.25,4,4\nNUAA,77.0,1,2\nSJTU,84.75,3,4\nXJTLU,82.4,5,5\n",
        )
        .unwrap();
        let rep = check_submission(None, None, &sub);
        assert!(rep.blocking.is_empty(), "median blocking: {:?}", rep.blocking);
        assert!(!rep.review.iter().any(|i| i.code == "policy_unsupported"));

        // 填成均值口径（83.67）与中位数策略不符 → 阻断
        std::fs::write(
            sub.join("summary.csv"),
            "school,avg_score,valid_n,total_n\nHIT,79.25,4,4\nNUAA,77.0,1,2\nSJTU,83.67,3,4\nXJTLU,82.4,5,5\n",
        )
        .unwrap();
        let rep2 = check_submission(None, None, &sub);
        assert!(rep2.blocking.iter().any(|i| i.code == "summary_wrong_value"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn impute_group_mean_has_its_own_branch() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_impmean_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        std::fs::write(
            sub.join("policy.json"),
            "{\"missing\":\"impute\",\"impute_method\":\"group_mean\",\"denominator\":\"total\"}",
        )
        .unwrap();
        // 均值填补后期望 SJTU 83.67/3/4（与 keep 基线巧合同值）
        let rep = check_submission(None, None, &sub);
        assert!(rep.blocking.is_empty(), "mean blocking: {:?}", rep.blocking);
        assert!(!rep.review.iter().any(|i| i.code == "policy_unsupported"));

        // 填成中位数口径（84.75）与均值策略不符 → 阻断
        std::fs::write(
            sub.join("summary.csv"),
            "school,avg_score,valid_n,total_n\nHIT,79.25,4,4\nNUAA,77.0,1,2\nSJTU,84.75,3,4\nXJTLU,82.4,5,5\n",
        )
        .unwrap();
        let rep2 = check_submission(None, None, &sub);
        assert!(rep2.blocking.iter().any(|i| i.code == "summary_wrong_value"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn unknown_impute_method_is_review() {
        let root = std::env::temp_dir().join(format!("shuhari_acc_impbad_{}", std::process::id()));
        let sub = root.join("submission");
        write_good_submission(&sub);
        std::fs::write(
            sub.join("policy.json"),
            "{\"missing\":\"impute\",\"impute_method\":\"ffill\",\"denominator\":\"total\"}",
        )
        .unwrap();
        let rep = check_submission(None, None, &sub);
        assert!(rep.blocking.is_empty(), "blocking: {:?}", rep.blocking);
        assert!(rep.review.iter().any(|i| i.code == "policy_unsupported"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
