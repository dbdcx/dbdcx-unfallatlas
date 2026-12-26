<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="logo/banner-dark-theme.svg">
    <img src="logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>Unfallatlas: Road Accidents in Germany</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The road accidents with injured people in Germany
since 2016, each with its place, from the Unfallatlas of the statistical offices. [More](docs/unfallatlas.md).

```sql
SELECT * FROM unfallatlas_accidents(2025) LIMIT 10
```

```sh
bazel build //:unfallatlas   # bazel-bin/unfallatlas.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
