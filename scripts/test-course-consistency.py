# 课程内容一致性校验：pandas_course.json + pandas_course_meta.json + bank 题库 + 数据资产哈希 + 前端学习地图映射
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TPL = ROOT / "workspace-template"
COURSE = TPL / "mcm" / "pandas_course.json"
META = TPL / "mcm" / "pandas_course_meta.json"
BANK_DIR = TPL / "bank"
KIT = TPL / "mcm" / "pandas_kit"
META_TS = ROOT / "src" / "courseMeta.ts"


def fail(msg):
    print("FAIL:", msg)
    sys.exit(1)


def judge_type_of(q):
    c0 = (q.get("test_cases") or [{}])[0]
    if c0.get("expect_csv"):
        return "expect_csv"
    if c0.get("expect_file"):
        return "expect_file"
    if c0.get("expect_json"):
        return "expect_json"
    return "output_contains"


def parse_day_questions():
    text = META_TS.read_text(encoding="utf-8")
    block = re.search(r"DAY_QUESTIONS[^{]*\{(.*?)\n\};", text, re.S)
    if not block:
        fail("在 src/courseMeta.ts 中找不到 DAY_QUESTIONS")
    out = {}
    for m in re.finditer(r"^\s*(\d+)\s*:\s*\[([^\]]*)\]", block.group(1), re.M):
        out[int(m.group(1))] = re.findall(r'"([^"]+)"', m.group(2))
    return out


def main():
    course = json.loads(COURSE.read_text(encoding="utf-8"))
    meta = json.loads(META.read_text(encoding="utf-8"))
    days = course.get("days") or []
    if len(days) != 15:
        fail(f"课程应为 15 单元，实际 {len(days)}")
    if meta.get("schema_version") != "1.1" or meta.get("content_version") != "1.2":
        fail("课程元数据版本不是 1.1 / 1.2")

    # 1) 数据资产哈希
    for ds in meta.get("datasets") or []:
        p = TPL / ds["path"]
        if not p.is_file():
            fail(f"数据资产缺失: {ds['path']}")
        # 行尾统一为 LF 再算哈希：Windows CI checkout 常把文本转成 CRLF
        actual = hashlib.sha256(p.read_bytes().replace(b"\r\n", b"\n")).hexdigest()
        if actual != ds["sha256"]:
            fail(f"数据资产哈希不一致: {ds['id']} {actual} != {ds['sha256']}")
    if len(meta.get("datasets") or []) != 7:
        fail("课程元数据应声明 7 个数据资产")

    # 2) 教程引用存在
    for d in days:
        tr = d.get("tutorial_ref") or ""
        if not tr or not (KIT / tr).is_file():
            fail(f"Day {d['day']} 教程引用不存在: {tr}")

    # 3) 题库、判题类型、前端学习地图映射一致
    bank = {}
    for p in sorted(BANK_DIR.glob("py-mcm-*.json")):
        q = json.loads(p.read_text(encoding="utf-8"))
        bank[q["id"]] = q
    if len(bank) != 13:
        fail(f"题库应为 13 题，实际 {len(bank)}")
    day_q = parse_day_questions()
    units = {u["day"]: u for u in meta.get("units") or []}
    if sorted(units) != list(range(1, 16)):
        fail("课程元数据 units 应覆盖 Day 1..15")
    for d in days:
        day = d["day"]
        u = units[day]
        if day_q.get(day, []) != u.get("question_ids", []):
            fail(f"Day {day} 前端映射 {day_q.get(day)} != 元数据 {u.get('question_ids')}")
        types = []
        for qid in u.get("question_ids", []):
            if qid not in bank:
                fail(f"Day {day} 引用的题号不在题库: {qid}")
            types.append(judge_type_of(bank[qid]))
        if types != u.get("judge_types", []):
            fail(f"Day {day} 判题类型不一致 {types} != {u.get('judge_types')}")
        if not u.get("validation_status"):
            fail(f"Day {day} 缺少 validation_status")

    # 4) 元数据声明的所有题号都被课程用到；且每道题的变体/参考解一致
    used = {qid for u in units.values() for qid in u.get("question_ids", [])}
    if used != set(bank):
        fail(f"题库与课程题号不一致: 仅题库有 {sorted(set(bank) - used)}，仅元数据有 {sorted(used - set(bank))}")
    for qid, q in bank.items():
        if not q.get("reference_code"):
            fail(f"{qid} 缺少 reference_code")
        if not q.get("test_cases"):
            fail(f"{qid} 缺少 test_cases")

    print(
        "PASS course consistency: 15 units, 13 questions, 7 assets sha256, tutorial refs, judge types, learning-map mapping"
    )


if __name__ == "__main__":
    main()
