import { api } from "./api";

/** 单题学习进度记录（kv: progress_v1） */
export interface QProgress {
  qid: string;
  /** 对应题库内容版本（与题库 JSON 的 content_version 对齐） */
  contentVersion: string;
  attempts: number;
  /** 普通用例通过次数 */
  passes: number;
  /** 变体用例通过次数（迁移） */
  variantPasses: number;
  lastAt: string;
  /** 最高提示级别（0=未看提示，1..n） */
  lastHint: number;
  lastOutcome: "pass" | "fail";
}

export type ProgressMap = Record<string, QProgress>;
export type ViewedDays = Record<string, string>;

const PROGRESS_KEY = "progress_v1";
const VIEWED_KEY = "viewed_days_v1";

export async function loadProgress(): Promise<ProgressMap> {
  try {
    const raw = await api.kvGet(PROGRESS_KEY);
    return raw ? (JSON.parse(raw) as ProgressMap) : {};
  } catch {
    return {};
  }
}

export async function loadViewedDays(): Promise<ViewedDays> {
  try {
    const raw = await api.kvGet(VIEWED_KEY);
    return raw ? (JSON.parse(raw) as ViewedDays) : {};
  } catch {
    return {};
  }
}

export async function recordViewedDay(day: number): Promise<void> {
  const m = await loadViewedDays();
  m[String(day)] = new Date().toISOString();
  await api.kvSet(VIEWED_KEY, JSON.stringify(m));
}

export async function recordJudge(
  qid: string,
  info: { variant: boolean; passed: boolean; hintLevel: number; contentVersion?: string },
): Promise<void> {
  const map = await loadProgress();
  const prev: QProgress = map[qid] ?? {
    qid,
    contentVersion: info.contentVersion ?? "1.1",
    attempts: 0,
    passes: 0,
    variantPasses: 0,
    lastAt: "",
    lastHint: 0,
    lastOutcome: "fail",
  };
  map[qid] = {
    ...prev,
    contentVersion: info.contentVersion ?? prev.contentVersion,
    attempts: prev.attempts + 1,
    passes: prev.passes + (info.passed && !info.variant ? 1 : 0),
    variantPasses: prev.variantPasses + (info.passed && info.variant ? 1 : 0),
    lastAt: new Date().toISOString(),
    lastHint: Math.max(prev.lastHint, info.hintLevel || 0),
    lastOutcome: info.passed ? "pass" : "fail",
  };
  await api.kvSet(PROGRESS_KEY, JSON.stringify(map));
}
