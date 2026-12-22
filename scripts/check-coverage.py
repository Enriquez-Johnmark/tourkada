#!/usr/bin/env python3
"""Fail when tests cover less of the code than they did.

Reads the summary that `cargo llvm-cov --json --summary-only` writes. Each floor is the
coverage measured when it was set, rounded down. Floors only go up. The files that keep
companies apart or sell seats have their own, so a gap there can't hide inside a good total.
"""

import json
import sys

TOTAL = 94.0
FILES = {
    "src/tenancy.rs": 96.0,
    "src/http/middleware/site.rs": 100.0,
    "src/http/middleware/staff_access.rs": 97.0,
    "src/actions/audit.rs": 98.0,
    "src/actions/staff.rs": 98.0,
    "src/actions/two_step.rs": 97.0,
    "src/actions/seats.rs": 98.0,
    "src/actions/bookings.rs": 96.0,
}

data = json.load(open(sys.argv[1], encoding="utf-8"))["data"][0]
covered = {file["filename"]: file["summary"]["lines"]["percent"] for file in data["files"]}
total = data["totals"]["lines"]["percent"]
problems = []

print(f"{total:6.2f}%  everything (floor {TOTAL}%)")
if total < TOTAL:
    problems.append(f"total coverage fell to {total:.2f}%, below {TOTAL}%")

for name, floor in FILES.items():
    found = [percent for path, percent in covered.items() if path.endswith("/" + name)]
    if not found:
        problems.append(f"{name} isn't in the report. If it moved, update scripts/check-coverage.py")
        continue
    print(f"{found[0]:6.2f}%  {name} (floor {floor}%)")
    if found[0] < floor:
        problems.append(f"coverage of {name} fell to {found[0]:.2f}%, below {floor}%")

for problem in problems:
    print(f"Coverage: {problem}", file=sys.stderr)
sys.exit(bool(problems))
