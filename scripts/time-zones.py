#!/usr/bin/env python3
"""Make resources/time-zones.txt again, from the time zone database of this computer. A country is on one line for each
clock it has. Zones that show the same time all year count as one, under the name of the first."""

from datetime import datetime, timedelta, timezone
from pathlib import Path
from zoneinfo import ZoneInfo

START = datetime(2026, 1, 1, tzinfo=timezone.utc)


def clock(zone: str):
    return tuple((START + timedelta(days=day)).astimezone(ZoneInfo(zone)).utcoffset() for day in range(0, 730, 7))


seen = set()
lines = []

for row in open("/usr/share/zoneinfo/zone.tab"):
    if row.startswith("#"):
        continue

    country, _, zone = row.split()[:3]

    if (country, clock(zone)) not in seen:
        seen.add((country, clock(zone)))
        lines.append(f"{country} {zone}")

path = Path(__file__).parent.parent / "resources" / "time-zones.txt"
path.write_text("\n".join(sorted(lines)) + "\n")
print(f"{path.name}: {len(lines)} lines")
