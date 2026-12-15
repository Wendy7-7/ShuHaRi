import { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useT } from "../i18n";
import { api, type Question } from "../api";
import { useApp } from "../store";
import { DAY_QUESTIONS, STATUS_LABEL, STATUS_ORDER, type UnitStatus } from "../courseMeta";
import {
  isReviewDue,
  isSnoozed,
  loadProgress,
  loadSnoozes,
  loadViewedDays,
  recordViewedDay,
  snoozeDay,
  type ProgressMap,
  type SnoozeMap,
  type ViewedDays,
} from "../progress";
import "./CourseMap.css";

interface CourseTask {
  id: string;
  instruction: string;
  hints?: Record<string, string>;
}

interface CourseDay {
  day: number;
  title: string;
  goal?: string;
  mcm_usage?: string;
  tutorial_ref?: string;
  tasks?: CourseTask[];
}

function statusOf(
  day: number,
  qids: string[],
  progress: ProgressMap,
  viewed: ViewedDays,
  solvedIds: string[],
  snoozes: SnoozeMap,
): UnitStatus {
  let anyPass = false;
  let anyVariant = false;
  let anyAttempt = false;
  let failLast = false;
  let due = false;
  for (const qid of qids) {
    const p = progress[qid];
    if (p) {
      anyAttempt = true;
      if (p.passes > 0 || p.variantPasses > 0) anyPass = true;
      if (p.variantPasses > 0) anyVariant = true;
      if (p.lastOutcome === "fail") failLast = true;
      if (isReviewDue(p)) due = true;
    } else if (solvedIds.includes(qid)) {
      // 旧版本只记录 solved_ids：保留为独立完成，但不算迁移通过
      anyPass = true;
    }
  }
  const snoozed = isSnoozed(snoozes, day);
  if (anyPass && (failLast || due) && !snoozed) return "review";
  if (anyVariant) return "migrated";
  if (anyPass) return "solo";
  if (viewed[String(day)] || anyAttempt) return "followed";
  return "todo";
}

export default function CourseMap() {
  const t = useT();
  const workspace = useApp((s) => s.workspace);
  const [days, setDays] = useState<CourseDay[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [progress, setProgress] = useState<ProgressMap>({});
  const [viewed, setViewed] = useState<ViewedDays>({});
  const [snoozes, setSnoozes] = useState<SnoozeMap>({});
  const [solvedIds, setSolvedIds] = useState<string[]>([]);
  const [questions, setQuestions] = useState<Question[]>([]);

  const reload = async () => {
    const [p, v, sn, solvedRaw, qs] = await Promise.all([
      loadProgress(),
      loadViewedDays(),
      loadSnoozes(),
      api.kvGet("solved_ids").catch(() => null),
      api.listQuestions().catch(() => [] as Question[]),
    ]);
    setProgress(p);
    setViewed(v);
    setSnoozes(sn);
    try {
      setSolvedIds(solvedRaw ? (JSON.parse(solvedRaw) as string[]) : []);
    } catch {
      setSolvedIds([]);
    }
    setQuestions(qs);
  };

  useEffect(() => {
    void reload();
  }, [workspace]);

  useEffect(() => {
    if (!workspace) return;
    let cancelled = false;
    setLoading(true);
    const path = `${workspace}/mcm/pandas_course.json`.replace(/\\/g, "/");
    invoke<string>("read_file", { path })
      .then((raw) => {
        if (cancelled) return;
        const parsed = JSON.parse(raw) as { days?: CourseDay[] };
        setDays(Array.isArray(parsed.days) ? parsed.days : []);
        setError(null);
      })
      .catch(() => {
        if (!cancelled) {
          setDays([]);
          setError("未找到 mcm/pandas_course.json（请确认工作区包含 mcm 教学材料）");
        }
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [workspace]);

  const qTitle = useMemo(() => {
    const m = new Map<string, string>();
    for (const q of questions) m.set(q.id, q.title);
    return m;
  }, [questions]);

  const rows = useMemo(
    () =>
      days.map((d) => {
        const qids = (DAY_QUESTIONS[d.day] ?? []).filter((id) => qTitle.has(id) || solvedIds.includes(id));
        const status = statusOf(d.day, qids, progress, viewed, solvedIds, snoozes);
        return { d, qids, status };
      }),
    [days, progress, viewed, solvedIds, snoozes, qTitle],
  );

  const counts = useMemo(() => {
    const c: Record<UnitStatus, number> = { todo: 0, followed: 0, solo: 0, migrated: 0, review: 0 };
    for (const r of rows) c[r.status]++;
    return c;
  }, [rows]);

  const openTutorial = async (d: CourseDay) => {
    if (!workspace || !d.tutorial_ref) return;
    const ref = d.tutorial_ref.replace(/\\/g, "/");
    const path = `${workspace}/mcm/pandas_kit/${ref.replace(/^\/+/, "")}`;
    await recordViewedDay(d.day).catch(() => {});
    useApp.getState().openReader(path);
    useApp.getState().setView("study");
    void reload();
  };
  const goPractice = () => useApp.getState().setView("practice");

  return (
    <div className="course-map">
      <div className="cm-header">
        <h2>{t("学习地图 · pandas 15 单元")}</h2>
        <p className="hint-text">
          {t("状态按证据计算：跟做完成=看过教程或尝试过；独立完成=普通用例通过；迁移通过=变体通过；待复习=通过后超过复习间隔（1/3/7/14 天）或最近一次未通过；可手动延后 3 天。")}
        </p>
        <div className="cm-summary">
          {STATUS_ORDER.map((s) => (
            <span key={s} className={"cm-chip cm-" + s}>
              {STATUS_LABEL[s]} {counts[s]}
            </span>
          ))}
        </div>
      </div>

      {loading && <div className="pane-empty">{t("加载课程地图…")}</div>}
      {!loading && error && <div className="pane-empty">{t(error)}</div>}
      {!loading && !error && (
        <div className="cm-list">
          {rows.map(({ d, qids, status }) => (
            <div key={d.day} className={"cm-card cm-card-" + status}>
              <div className="cm-card-head">
                <span className="cm-day">Day {d.day}</span>
                <span className="cm-title">{d.title}</span>
                <span className={"cm-status cm-" + status}>{STATUS_LABEL[status]}</span>
              </div>
              {d.goal && <div className="cm-goal">目标：{d.goal}</div>}
              {d.mcm_usage && <div className="cm-usage">美赛用途：{d.mcm_usage}</div>}
              {qids.length > 0 && (
                <div className="cm-qids">
                  {qids.map((id) => (
                    <span key={id} className="cm-qtag">
                      {qTitle.get(id) ?? id}
                    </span>
                  ))}
                </div>
              )}
              {d.tasks && d.tasks.length > 0 && (
                <details className="cm-tasks">
                  <summary>{t("本单元任务")}（{d.tasks.length}）</summary>
                  <ul>
                    {d.tasks.map((tk) => (
                      <li key={tk.id}>
                        {tk.instruction}
                        {tk.hints && Object.keys(tk.hints).length > 0 && (
                          <details className="cm-hints">
                            <summary>{t("提示")}</summary>
                            {Object.entries(tk.hints).map(([lv, txt]) => (
                              <div key={lv} className="cm-hint-line">
                                {lv.toUpperCase()}：{txt}
                              </div>
                            ))}
                          </details>
                        )}
                      </li>
                    ))}
                  </ul>
                </details>
              )}
              <div className="cm-actions">
                {d.tutorial_ref && (
                  <button className="btn-sm" onClick={() => void openTutorial(d)}>
                    {t("打开教程")}
                  </button>
                )}
                {qids.length > 0 && (
                  <button className="btn-sm" onClick={goPractice}>
                    {t("去题库练习")}
                  </button>
                )}
                {status === "review" && (
                  <button
                    className="btn-sm"
                    title={t("手动跳过本次复习，3 天后再提醒")}
                    onClick={() => void snoozeDay(d.day).then(reload)}
                  >
                    {t("稍后复习（3 天）")}
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
