#!/usr/bin/env python3
"""Fail when AGENTS.md, a skill or a document names something that no longer exists.

Checks that every skill has a valid heading, a link in .claude/skills and a mention in
AGENTS.md, and that files, links, npm scripts, tests in the roadmap and framework guides exist.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKILLS = ROOT / ".agents" / "skills"
LINKS = ROOT / ".claude" / "skills"
problems: list[str] = []


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


skills = sorted(path.name for path in SKILLS.iterdir() if path.is_dir())
agents = read(ROOT / "AGENTS.md")

for name in skills:
    file = SKILLS / name / "SKILL.md"
    if not file.is_file():
        problems.append(f"skill {name} has no SKILL.md")
        continue
    heading = re.match(r"---\n(.*?)\n---\n", read(file), re.DOTALL)
    fields = dict(re.findall(r"^([a-z-]+): *(.*)$", heading.group(1), re.MULTILINE)) if heading else {}
    if fields.get("name") != name:
        problems.append(f"skill {name} must have a heading with `name: {name}`")
    if not fields.get("description"):
        problems.append(f"skill {name} has no description")
    if (LINKS / name).resolve() != (SKILLS / name).resolve() or not (LINKS / name).exists():
        problems.append(f".claude/skills/{name} doesn't point to the skill, so Claude Code can't see it")
    if not re.search(rf"`/?{re.escape(name)}`", agents):
        problems.append(f"AGENTS.md doesn't mention the skill {name}")

for link in LINKS.iterdir():
    if link.name not in skills:
        problems.append(f".claude/skills/{link.name} has no skill behind it")

if not re.search(r"^@AGENTS\.md$", read(ROOT / "CLAUDE.md"), re.MULTILINE):
    problems.append("CLAUDE.md must import AGENTS.md")

# Skills copied from other projects talk about their own files, so only our documents are checked for these.
ours = [*ROOT.glob("*.md"), *(ROOT / "docs").rglob("*.md"), SKILLS / "tourkada-company-isolation" / "SKILL.md"]
scripts = set(json.loads(read(ROOT / "package.json"))["scripts"])
rust = "\n".join(read(path) for folder in ("src", "tests") for path in (ROOT / folder).rglob("*.rs"))

for path in ours:
    text = read(path)
    where = path.relative_to(ROOT)
    for target in re.findall(r"\]\(([^)#\s]+)(?:#[^)]*)?\)", text):
        if not re.match(r"[a-z]+:", target) and not (path.parent / target).exists():
            problems.append(f"{where}: the link to {target} is broken")
    for script in re.findall(r"npm run (?:--silent )?([a-z][a-z:-]*)", text):
        if script not in scripts:
            problems.append(f"{where}: `npm run {script}` isn't in package.json")
    for file in re.findall(r"`((?:scripts|src|tests|docs|resources|database|\.github)/[\w./-]+\.\w+)`", text):
        if not (ROOT / file).exists():
            problems.append(f"{where}: {file} doesn't exist")

for test in re.findall(r"\(`([a-z0-9_]+)`(?:[,)])", read(ROOT / "docs/planning/ROADMAP.md")):
    if f"fn {test}(" not in rust:
        problems.append(f"docs/planning/ROADMAP.md: there is no test named {test}")

# Cargo's offline list of packages needs all of them, including those for other systems.
subprocess.run(["cargo", "fetch", "--locked"], cwd=ROOT, check=True, capture_output=True)
helper = SKILLS / "writing-laravel-rust-apps" / "scripts" / "docs-path.mjs"
guides = Path(subprocess.run(["node", helper], cwd=ROOT, check=True, capture_output=True, text=True).stdout.strip())
for name in skills:
    if name == "ai-sdk":
        continue  # laravel-rust 0.4.0 has no AI guide, and no AI feature is planned.
    text = read(SKILLS / name / "SKILL.md")
    for guide in {*re.findall(r"<docs>/([a-z-]+\.md)", text)}:
        if not (guides / guide).is_file():
            problems.append(f"skill {name}: the framework has no guide named {guide}")

for problem in problems:
    print(f"Instructions: {problem}", file=sys.stderr)
if problems:
    sys.exit(1)
print(f"{len(skills)} skills are linked and listed, and everything the documents name exists.")
