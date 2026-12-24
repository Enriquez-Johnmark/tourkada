#!/usr/bin/env python3
"""Make the files in resources/maps/ again. Nobody needs this day to day: islands rarely move.

It needs `pip install shapely`, and these folders and files:

    pip download --no-deps basemap-data-hires    the coastline (GSHHG), unzipped into <hires>
    https://download.geonames.org/export/dump/PH.zip            unzipped into <geonames>
    https://download.geonames.org/export/dump/admin2Codes.txt   into <geonames>
    https://download.geonames.org/export/dump/cities500.zip     unzipped into <geonames>
    https://download.geonames.org/export/dump/admin1CodesASCII.txt   into <geonames>
    https://download.geonames.org/export/dump/allCountries.zip       into <geonames>, as it is

    python3 scripts/map-data.py <hires> <geonames>

docs/licenses/maps.md says who made the data and what we owe them.
"""

import array
import heapq
import io
import json
import re
import sys
import zipfile
from collections import defaultdict
from math import cos, radians
from pathlib import Path

from shapely import clip_by_rect
from shapely.geometry import LineString, Polygon, box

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
    """A lake is a ring inside a ring."""
    for ring in sorted(rings(folder), key=len, reverse=True):
        steps = walk(ring)

        if len(steps) >= 6:
            yield steps


def walk(points):
    """A line starts at a point and goes on with the steps from there."""
    steps = list(points[0])

    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        if (x0, y0) != (x1, y1):
            steps += [x1 - x0, y1 - y0]

    return steps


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


# Every other country has a smaller map of its own, so that a guest only loads the one they look at.
MOST_TOWNS = 1500
MOST_SIGHTS = 800
MOST_POINTS = 20_000
# In degrees, around the towns.
AROUND = 0.5


def world_places(folder: Path):
    """The largest towns and the best known sights of each country, under the name that an English reader knows."""
    provinces = {}
    towns = defaultdict(list)
    sights = defaultdict(list)
    kinds = {kind for group in KINDS[1:] for kind in group} | {"BAY", "TMPL", "SHRN", "PGDA", "CSTL", "PAL", "MNMT", "TOWR"}

    for line in open(folder / "admin1CodesASCII.txt", encoding="utf-8"):
        code, _, name = line.split("\t")[:3]
        provinces[code] = name

    def place(row, weight: int):
        name = row[1] if all(ord(letter) < 256 for letter in row[1]) else row[2]
        province = provinces.get(f"{row[8]}.{row[10]}", "")
        label = f"{name}, {province}" if province and province != name else name

        return weight, name, label, round(float(row[4]), 4), round(float(row[5]), 4)

    for line in open(folder / "cities500.txt", encoding="utf-8"):
        row = line.rstrip("\n").split("\t")
        towns[row[8]].append(place(row, int(row[14])))

    # A sight that travelers know has a name in many languages...
    with zipfile.ZipFile(folder / "allCountries.zip") as archive, archive.open("allCountries.txt") as file:
        for line in io.TextIOWrapper(file, encoding="utf-8"):
            row = line.rstrip("\n").split("\t")

            if row[7] in kinds and row[3].count(",") >= 2 and row[8] in towns:
                heapq.heappush(sights[row[8]], place(row, row[3].count(",")))

                if len(sights[row[8]]) > MOST_SIGHTS:
                    heapq.heappop(sights[row[8]])

    for country, rows in towns.items():
        found = {}

        for _, name, label, latitude, longitude in heapq.nlargest(MOST_TOWNS, rows) + sorted(sights[country])[::-1]:
            found.setdefault(label, [label, len(name), latitude, longitude])

        towns_only = [[label, len(name), latitude, longitude] for _, name, label, latitude, longitude in rows]
        yield country, frame_of(towns_only), sorted(found.values())


def frame_of(rows):
    """Where nearly all towns are, so that one far island doesn't make the map a map of the ocean."""
    # A country on both sides of the 180th meridian keeps the side with most of its towns...
    if max(row[3] for row in rows) - min(row[3] for row in rows) > 300:
        is_east = sum(row[3] > 0 for row in rows) * 2 > len(rows)
        rows = [row for row in rows if (row[3] > 0) == is_east]

    across, down = sorted(row[3] for row in rows), sorted(row[2] for row in rows)
    few = len(rows) // 200

    return across[few] - AROUND, down[few] - AROUND, across[-1 - few] + AROUND, down[-1 - few] + AROUND


def around(frame):
    """A map on a page is wide or square, whatever the shape of the country, so it needs the land beside it."""
    west, south, east, north = frame
    shrink = cos(radians((south + north) / 2))
    across, down = (east - west) * shrink, north - south
    width, height = max(across * 1.5, down * 2.6) / shrink, max(down * 1.5, across * 1.4)
    middle = (west + east) / 2, (south + north) / 2

    return (
        max(middle[0] - width / 2, -180),
        max(middle[1] - height / 2, -90),
        min(middle[0] + width / 2, 180),
        min(middle[1] + height / 2, 84),
    )


def shapes(folder: Path, name: str, detail: str):
    data = folder / "mpl_toolkits" / "basemap_data"
    is_land = name == "gshhs"

    with open(data / f"{name}_{detail}.dat", "rb") as points:
        for line in open(data / f"{name}meta_{detail}.dat"):
            level, _, _, south, north, start, length = line.split()[:7]

            if is_land and int(level) > 2:
                continue

            points.seek(int(start))
            numbers = array.array("f", points.read(int(length)))
            shape = list(zip(numbers[::2], numbers[1::2]))

            if len(shape) > (3 if is_land else 1):
                west, east = min(x for x, _ in shape), max(x for x, _ in shape)
                yield level, (west, float(south), east, float(north)), (Polygon if is_land else LineString)(shape)


def country_map(frame, land_shapes, border_shapes):
    west, south, east, north = around(frame)
    seen = [
        (is_land, level, clip_by_rect(shape, west, south, east, north))
        for is_land, found in ((True, land_shapes), (False, border_shapes))
        for level, (left, bottom, right, top), shape in found
        if left < east and right > west and bottom < north and top > south
    ]
    # About one pixel of a map of the whole country, unless that is still too much to load...
    size = max(frame[2] - frame[0], frame[3] - frame[1]) / 10_000

    while True:
        steps = max(20, round(1 / size))
        rings, borders = [], []

        for is_land, level, shape in seen:
            for part in getattr(shape, "geoms", [shape]):
                if part.is_empty or part.geom_type not in ("Polygon", "LineString"):
                    continue
                if is_land and part.area < size * size * (4 if level == "1" else 400):
                    continue

                line = part.simplify(size, preserve_topology=False)

                for piece in getattr(line, "geoms", [line]):
                    if piece.is_empty:
                        continue

                    points = piece.exterior.coords[:-1] if is_land else piece.coords
                    walked = walk([(round(x * steps), round(y * steps)) for x, y in points])

                    if len(walked) >= (6 if is_land else 4):
                        (rings if is_land else borders).append(walked)

        if sum(map(len, rings + borders)) / 2 <= MOST_POINTS:
            break

        size *= 1.4

    return {
        "steps": steps,
        "frame": [round(edge, 2) for edge in frame],
        "rings": sorted(rings, key=len, reverse=True),
        "borders": borders,
    }


def world(hires: Path, geonames: Path) -> None:
    fine, coarse = list(shapes(hires, "gshhs", "f")), list(shapes(hires, "gshhs", "h"))
    borders = list(shapes(hires, "countries", "h"))

    for country, frame, rows in sorted(world_places(geonames)):
        if country == "PH":
            continue

        is_small = max(frame[2] - frame[0], frame[3] - frame[1]) < 9
        write(f"countries/{country}.json", country_map(frame, fine if is_small else coarse, borders))
        write(f"places/{country}.json", rows)


def write(name: str, data) -> None:
    path = Path(__file__).parent.parent / "resources" / "maps" / name
    path.parent.mkdir(exist_ok=True)
    path.write_text(json.dumps(data, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"{path.name}: {path.stat().st_size // 1024} KB")


if __name__ == "__main__":
    write("philippines.json", {"steps": STEPS, "rings": list(land(Path(sys.argv[1])))})
    write("places.json", list(places(Path(sys.argv[2]))))
    world(Path(sys.argv[1]), Path(sys.argv[2]))
