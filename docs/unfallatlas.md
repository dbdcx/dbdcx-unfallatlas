# unfallatlas

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The road accidents with injured people in Germany
since 2016, each with its place, from the Unfallatlas of the statistical offices.

| Function | |
| --- | --- |
| [`unfallatlas_accidents`](#unfallatlas_accidents) | The accidents of a year |

An argument that is left out or NULL has its default.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://www.opengeodata.nrw.de`. The source allows requests from other
origins (CORS), so browsers can read it, and needs no key.

## Functions

### unfallatlas_accidents

`unfallatlas_accidents(year)`: The accidents of a year.

```sql
SELECT * FROM unfallatlas_accidents(2025) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `year` | bigint | required | the year, 2016 or later |

| Column | Type | |
| --- | --- | --- |
| `id` | varchar | Id of the accident; some years have none. |
| `state` | varchar | Number of the state, 2 digits. Some states are missing in the first years, e.g. Nordrhein-Westfalen (05) before 2019 and Mecklenburg-Vorpommern (13) before 2020. With the next three columns it is the official municipality key (AGS). |
| `region` | varchar | Number of the administrative region, 1 digit. |
| `district` | varchar | Number of the district, 2 digits. |
| `municipality` | varchar | Number of the municipality, 3 digits. |
| `year` | bigint | Year. |
| `month` | bigint | Month, 1 to 12. |
| `hour` | bigint | Hour, 0 to 23. |
| `weekday` | bigint | Day of the week, 1 for Sunday to 7 for Saturday. |
| `category` | bigint | 1: people killed, 2: people seriously injured, 3: people slightly injured. |
| `kind` | bigint | Kind of the accident, 0 to 9, e.g. 6 for a collision with a pedestrian. |
| `type` | bigint | Type of the accident, 1 to 7, e.g. 2 for one while turning off. |
| `light` | bigint | 0: daylight, 1: twilight, 2: darkness. |
| `road_condition` | bigint | 0: dry, 1: wet or slippery, 2: icy. |
| `with_bicycle` | boolean | Whether a bicycle was involved. |
| `with_car` | boolean | Whether a car was involved. |
| `with_pedestrian` | boolean | Whether a pedestrian was involved. |
| `with_motorcycle` | boolean | Whether a motorcycle was involved. |
| `with_goods_vehicle` | boolean | Whether a goods vehicle over 3.5 t was involved. In 2016 and 2017 these count as `with_other`; 2017 is NULL. |
| `with_other` | boolean | Whether another vehicle was involved, such as a bus or a tram. |
| `longitude` | double | Longitude (WGS84). |
| `latitude` | double | Latitude (WGS84). |
| `easting` | double | Easting on the road network, m (EPSG:25832). |
| `northing` | double | Northing on the road network, m (EPSG:25832). |
| `plausibility` | bigint | How the place was checked, 1: regular, 2: extended, for accidents with bicycles; since 2023. |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

The first request reads the list of the years, the second the ZIP file of the year, about 13 MB. It stays in memory
and is unpacked in pieces. The files name some fields differently from year to year; the columns are always the same,
and NULL if a year does not have them.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:unfallatlas` builds `bazel-bin/unfallatlas.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The data:

| Source | License | Attribution |
| --- | --- | --- |
| [Unfallatlas](https://unfallatlas.statistikportal.de/) | Data licence Germany – attribution – Version 2.0 (dl-de/by-2-0), according to its entry in GovData | Statistische Ämter des Bundes und der Länder |
