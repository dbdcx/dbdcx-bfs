# bfs

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The gamma radiation at the probes of the Bundesamt
für Strahlenschutz, the UV index, and radon in homes.

| Function | |
| --- | --- |
| [`bfs_radiation`](#bfs_radiation) | Gamma radiation at every probe, the last hour |
| [`bfs_radiation_history`](#bfs_radiation_history) | Gamma radiation at a probe: hours of the last week, or days of the last year |
| [`bfs_uv_index`](#bfs_uv_index) | Highest UV index of each day at the stations, since 1996 |
| [`bfs_radon_homes`](#bfs_radon_homes) | Radon in homes by municipality |

An argument that is left out or NULL has its default. `end` is a word of SQL and needs quotes: `"end" => …`.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://www.imis.bfs.de`. The source allows requests from other
origins (CORS), so browsers can read it, and needs no key.

## Functions

### bfs_radiation

`bfs_radiation()`: Gamma radiation at every probe, the last hour.

```sql
SELECT * FROM bfs_radiation() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `station` | varchar | Number of the probe, which `bfs_radiation_history` takes. |
| `international_id` | varchar | International id of the probe. |
| `name` | varchar | Place of the probe. |
| `postal_code` | varchar | Postal code. |
| `status` | varchar | State of the probe, in German, e.g. in Betrieb. |
| `elevation` | double | Height above sea level, m. |
| `start` | timestamp with time zone | Begin of the hour. |
| `end` | timestamp with time zone | End of the hour. |
| `value` | double | Gamma dose rate, in the unit. |
| `value_cosmic` | double | Its cosmic part. |
| `value_terrestrial` | double | Its terrestrial part. |
| `unit` | varchar | Unit, µSv/h. |
| `validated` | boolean | Whether the value was checked. |
| `geometry` | varchar | The place as WKT, longitude and latitude (WGS84). |

### bfs_radiation_history

`bfs_radiation_history(station, resolution => …)`: Gamma radiation at a probe: hours of the last week, or days of the last year.

```sql
SELECT * FROM bfs_radiation_history('072351521') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `station` | varchar | required | number of the probe (from bfs_radiation), 9 digits |
| `resolution` | varchar | hour | `hour` for the last 7 days or `day` for the last year |

| Column | Type | |
| --- | --- | --- |
| `station` | varchar | Number of the probe. |
| `name` | varchar | Place of the probe. |
| `start` | timestamp with time zone | Begin of the hour or day. |
| `end` | timestamp with time zone | End of the hour or day. |
| `value` | double | Gamma dose rate, in the unit. |
| `unit` | varchar | Unit, µSv/h. |
| `validated` | boolean | Whether the value was checked. |

### bfs_uv_index

`bfs_uv_index(station => …, start => …, "end" => …)`: Highest UV index of each day at the stations, since 1996.

```sql
SELECT * FROM bfs_uv_index('HP', start => '2026-07-01') LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `station` | varchar | all stations | id of the station, e.g. HP |
| `start` | varchar |  | first date, e.g. 2026-07-01 |
| `end` | varchar |  | last date |

| Column | Type | |
| --- | --- | --- |
| `station` | varchar | Id of the station. |
| `name` | varchar | Place of the station. |
| `operator` | varchar | Who runs the station. |
| `date` | date | Day. |
| `uv_index` | double | Highest UV index of the day. |
| `geometry` | varchar | The place as WKT, longitude and latitude (WGS84). |

### bfs_radon_homes

`bfs_radon_homes()`: Radon in homes by municipality.

```sql
SELECT * FROM bfs_radon_homes() LIMIT 10
```

| Column | Type | |
| --- | --- | --- |
| `municipality_key` | varchar | Official municipality key (AGS), 8 digits. |
| `name` | varchar | Name of the municipality. |
| `kind` | varchar | Kind of the municipality, e.g. Stadt. |
| `radon` | double | The value `AM` of the source, which does not describe it. By its name it is the arithmetic mean of the radon concentration, presumably in Bq/m³. |
| `geometry` | varchar | The area as WKT, longitude and latitude (WGS84). |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One request returns all features of a layer. Features are parsed one by one.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:bfs` builds `bazel-bin/bfs.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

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
| [BfS](https://odlinfo.bfs.de/) | Data licence Germany – attribution – Version 2.0 (dl-de/by-2-0) for the gamma radiation, according to its entries in GovData; not checked for UV and radon | Bundesamt für Strahlenschutz |
