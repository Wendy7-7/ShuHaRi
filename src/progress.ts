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
const SNOOZE_KEY = "review_snooze_v1";

/** 复习间隔（天）：第 1 次通过后 1 天、第 2 次 3 天、第 3 次 7 天、此后 14 天 */
export const REVIEW_INTERVALS_DAYS = [1, 3, 7, 14];

export type SnoozeMap = Record<string, string>;

/** 基于最近一次记录判断是否到复习时间（最近一次未通过 → 立即待复习） */
export function isReviewDue(rec: QProgress, now = Date.now()): boolean {
  if (rec.lastOutcome === "fail") return true;
  const passes = rec.passes + rec.variantPasses;
  if (passes <= 0) return false;
  const idx = Math.min(passes - 1, REVIEW_INTERVALS_DAYS.length - 1);
  const at = Date.parse(rec.lastAt);
  if (Number.isNaN(at)) return false;
  return now - at >= REVIEW_INTERVALS_DAYS[idx] * 86400000;
}

export async function loadSnoozes(): Promise<SnoozeMap> {
  try {
    const raw = await api.kvGet(SNOOZE_KEY);
    return raw ? (JSON.parse(raw) as SnoozeMap) : {};
  } catch {
    return {};
  }
}

/** 手动延后该单元的复习（默认 3 天） */
export async function snoozeDay(day: number, days = 3): Promise<void> {
  const m = await loadSnoozes();
  m[String(day)] = new Date(Date.now() + days * 86400000).toISOString();
  await api.kvSet(SNOOZE_KEY, JSON.stringify(m));
}

export function isSnoozed(snoozes: SnoozeMap, day: number, now = Date.now()): boolean {
  const until = Date.parse(snoozes[String(day)] ?? "");
  return !Number.isNaN(until) && until > now;
}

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
