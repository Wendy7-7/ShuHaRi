// pandas 15 单元 → 题库题号映射（与 workspace-template/mcm/pandas_kit/README.md 的映射表保持一致）
export const DAY_QUESTIONS: Record<number, string[]> = {
  1: ["py-mcm-01"],
  2: ["py-mcm-04"],
  3: ["py-mcm-03", "py-mcm-05"],
  4: [],
  5: [],
  6: ["py-mcm-02", "py-mcm-05"],
  7: ["py-mcm-06"],
  8: ["py-mcm-03"],
  9: ["py-mcm-12"],
  10: ["py-mcm-08", "py-mcm-09"],
  11: ["py-mcm-07", "py-mcm-10", "py-mcm-11"],
  12: ["py-mcm-10", "py-mcm-11"],
  13: [],
  14: ["py-mcm-13"],
  15: [],
};

export type UnitStatus = "todo" | "followed" | "solo" | "migrated" | "review";

export const STATUS_LABEL: Record<UnitStatus, string> = {
  todo: "未开始",
  followed: "跟做完成",
  solo: "独立完成",
  migrated: "迁移通过",
  review: "待复习",
};

export const STATUS_ORDER: UnitStatus[] = ["todo", "followed", "solo", "migrated", "review"];
