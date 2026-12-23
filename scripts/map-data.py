#!/usr/bin/env python3
"""Make the files in resources/maps/ again. Nobody needs this day to day: islands rarely move.

It needs `pip install shapely`, and these three folders and files:

    pip download --no-deps basemap-data-hires    the coastline (GSHHG), unzipped into <hires>
    https://download.geonames.org/export/dump/PH.zip            unzipped into <geonames>
    https://download.geonames.org/export/dump/admin2Codes.txt   into <geonames>

    python3 scripts/map-data.py <hires> <geonames>

docs/licenses/maps.md says who made the data and what we owe them.
"""

import array
import json
import re
import sys
from pathlib import Path

from shapely.geometry import Polygon, box

# The Philippines with some sea around it. `ItineraryStop` accepts the same places.
WEST, SOUTH, EAST, NORTH = 116.0, 4.2, 127.2, 21.4
# Whole numbers make a small file. One step is about 55 metres.
STEPS = 2000
SMALLEST_LAKE = 5e-4

# Towns first, because most of what shares a name is named after its town.
KINDS = [
    ["PPLC", "PPLA", "PPLA2", "PPLA3"],
    ["ISL", "ISLS", "BCH", "BCHS", "RF", "RFC"],
    ["FLLS", "LK", "LGN", "SPNG", "SPNT", "COVE", "CAVE", "VLC", "MT", "HLLS", "PEN"],
    ["PRK", "RESN", "HSTS", "RUIN", "FT", "LTHSE", "PIER", "PRT", "AIRP", "FY", "MUS", "ZOO", "GDN"],
]


def rings(folder: Path):
    data = folder / "mpl_toolkits" / "basemap_data"
    frame = box(WEST, SOUTH, EAST, NORTH)

    with open(data / "gshhs_f.dat", "rb") as points:
        for line in open(data / "gshhsmeta_f.dat"):
            level, _, _, south, north, start, length = line.split()[:7]

            if float(north) < SOUTH or float(south) > NORTH:
                continue

            points.seek(int(start))
            numbers = array.array("f", points.read(int(length)))
            shape = list(zip(numbers[::2], numbers[1::2]))

            if max(x for x, _ in shape) < WEST or min(x for x, _ in shape) > EAST:
                continue

            part = Polygon(shape).buffer(0).intersection(frame).simplify(0.0006)

            for polygon in getattr(part, "geoms", [part]):
                if polygon.is_empty or (level != "1" and polygon.area < SMALLEST_LAKE):
                    continue

                yield [(round(x * STEPS), round(y * STEPS)) for x, y in polygon.exterior.coords[:-1]]


def land(folder: Path):
    """Each ring starts at a point and goes on with the steps from there. A lake is a ring inside a ring."""
    for ring in sorted(rings(folder), key=len, reverse=True):
        steps = list(ring[0])

        for (x0, y0), (x1, y1) in zip(ring, ring[1:]):
            if (x0, y0) != (x1, y1):
                steps += [x1 - x0, y1 - y0]

        if len(steps) >= 6:
            yield steps


def places(folder: Path):
    provinces = {}

    for line in open(folder / "admin2Codes.txt", encoding="utf-8"):
        code, name = line.split("\t")[:2]
        provinces[code] = re.sub(r"^(Province of|City of) ", "", name)

    order = {code: group for group, codes in enumerate(KINDS) for code in codes}
    found = {}

    for line in open(folder / "PH.txt", encoding="utf-8"):
        row = line.rstrip("\n").split("\t")
        name, latitude, longitude, kind = row[1], float(row[4]), float(row[5]), row[7]

        if kind not in order or not (WEST < longitude < EAST and SOUTH < latitude < NORTH):
            continue

        province = provinces.get(f"PH.{row[10]}.{row[11]}", "")
        name = name.removesuffix(f", {province}") if province else name
        label = f"{name}, {province}" if province and province != name else name

        if label not in found or order[kind] < found[label][0]:
            found[label] = (order[kind], name, label, round(latitude, 5), round(longitude, 5))

    for _, name, label, latitude, longitude in sorted(found.values()):
        yield [label, len(name), latitude, longitude]


def write(name: str, data) -> None:
    path = Path(__file__).parent.parent / "resources" / "maps" / name
    path.write_text(json.dumps(data, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"{path.name}: {path.stat().st_size // 1024} KB")


if __name__ == "__main__":
    write("philippines.json", {"steps": STEPS, "rings": list(land(Path(sys.argv[1])))})
    write("places.json", list(places(Path(sys.argv[2]))))
