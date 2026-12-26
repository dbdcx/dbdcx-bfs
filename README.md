<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>BfS: Radiation and UV in Germany</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The gamma radiation at the probes of the Bundesamt
für Strahlenschutz, the UV index, and radon in homes. [More](docs/bfs.md).

```sql
SELECT * FROM bfs_radiation() LIMIT 10
```

```sh
bazel build //:bfs   # bazel-bin/bfs.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
