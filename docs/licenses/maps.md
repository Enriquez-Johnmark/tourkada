# The map data

The files in `resources/maps/` are made from the work of others by `scripts/map-data.py`. The app sends them to visitors of a trip page and to staff who edit a package.

## `philippines.json`: the coast

From GSHHG 2.3.6, a Global Self-consistent, Hierarchical, High-resolution Geography Database, by Paul Wessel and Walter H. F. Smith. License: GNU Lesser General Public License, version 3 or later ([lgpl-3.0.txt](lgpl-3.0.txt), with [gpl-3.0.txt](gpl-3.0.txt)). Source: <https://www.soest.hawaii.edu/pwessel/gshhg/>, taken from the Python package `basemap-data-hires` 2.0.0.

Changed on 2026-12-23: only the Philippines, with fewer points, rounded to about 55 metres. The changed file has the same license.

## `places.json`: towns, islands, beaches and sights

From GeoNames, <https://www.geonames.org/>. License: Creative Commons Attribution 4.0, <https://creativecommons.org/licenses/by/4.0/>.

Changed on 2026-12-23: only places in the Philippines that a trip may go to, with the name of their province.

## `countries/` and `places/`: every other country

One file for each country, made on 2026-12-24 by the same script. The coast, the lakes and the borders are from GSHHG 2.3.6 (its borders are from the World Data Bank II), with the same source and license as above, cut to the country with some land around it and with fewer points. The places are from GeoNames, with the license above: the 1,500 largest towns of each country, and the 800 sights with a name in the most languages.

`resources/time-zones.txt` comes from the time zone database (<https://www.iana.org/time-zones>), which is in the public domain. `scripts/time-zones.py` makes it.

## What we owe

The line under each map names both. Keep it there, and keep this page with the files.
