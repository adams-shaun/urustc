# Benchmark measurement age

Compared with main [`d0c3ed3a7`](https://github.com/urustc/urustc/commit/d0c3ed3a7c69c066fd3838a316a724471b4af2d5).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| Public programs | EPYC | AMD EPYC 7763 64-Core Processor | [`85cf16510`](https://github.com/urustc/urustc/commit/85cf165105eee76f4e46893aa9568dad063cc159) | 2026-12-28T17:58:17Z | 37 commits | [Results](epyc/report.md) |
| cppgm | EPYC | AMD EPYC 9V45 96-Core Processor | [`0eaa909ab`](https://github.com/urustc/urustc/commit/0eaa909ab45cd8c74b4adc90aba399f2b4eb34dd) | 2026-12-28T17:18:58Z | 40 commits | [Results](epyc/self-build.md) |
| index-cpp | EPYC | AMD EPYC 9V74 80-Core Processor | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 9V45 96-Core Processor | [`85cf16510`](https://github.com/urustc/urustc/commit/85cf165105eee76f4e46893aa9568dad063cc159) | 2026-12-28T17:58:17Z | 37 commits | [Results](simdjson/epyc/report.md) |
| godot | EPYC | AMD EPYC 7763 64-Core Processor | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](godot/epyc/report.md) |
| boost/o3 | EPYC | AMD EPYC 9V45 96-Core Processor | [`68bc9028a`](https://github.com/urustc/urustc/commit/68bc9028afd923c4b448d6972bd7e06242006911) | 2026-12-27T11:18:45Z | 176 commits (stale badge) | [Results](boost/o3/epyc/report.md) |
| internal | EPYC | AMD EPYC 9V74 80-Core Processor | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](internal/epyc/report.md) |
| wasm | EPYC | AMD EPYC 9V74 80-Core Processor | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](wasm/epyc/report.md) |
| wasm-selfbuild | EPYC | AMD EPYC 9V45 96-Core Processor | [`85cf16510`](https://github.com/urustc/urustc/commit/85cf165105eee76f4e46893aa9568dad063cc159) | 2026-12-28T17:58:17Z | 37 commits | [Results](wasm-selfbuild/epyc/report.md) |
| rust-self-build | EPYC | AMD EPYC 7763 64-Core Processor | [`85cf16510`](https://github.com/urustc/urustc/commit/85cf165105eee76f4e46893aa9568dad063cc159) | 2026-12-28T17:58:17Z | 37 commits | [Results](rust-self-build/epyc/report.md) |
| rust-codegen | EPYC | AMD EPYC 9V45 96-Core Processor | [`85cf16510`](https://github.com/urustc/urustc/commit/85cf165105eee76f4e46893aa9568dad063cc159) | 2026-12-28T17:58:17Z | 37 commits | [Results](rust-codegen/epyc/report.md) |
| rust-std | EPYC | AMD EPYC 7763 64-Core Processor | [`42e8d622e`](https://github.com/urustc/urustc/commit/42e8d622e1e56249f513ef5869c2fdfe64e2f1a9) | 2026-12-27T08:02:49Z | 184 commits (stale badge) | [Results](rust-std/epyc/report.md) |
| rust-crates | EPYC | AMD EPYC 9V45 96-Core Processor | [`85cf16510`](https://github.com/urustc/urustc/commit/85cf165105eee76f4e46893aa9568dad063cc159) | 2026-12-28T17:58:17Z | 37 commits | [Results](rust-crates/epyc/report.md) |
| rust-runtime | EPYC | AMD EPYC 9V74 80-Core Processor | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](rust-runtime/epyc/report.md) |
| rust-wasm | EPYC | AMD EPYC 9V74 80-Core Processor | [`85cf16510`](https://github.com/urustc/urustc/commit/85cf165105eee76f4e46893aa9568dad063cc159) | 2026-12-28T17:58:17Z | 37 commits | [Results](rust-wasm/epyc/report.md) |
| Public programs | Intel | Intel(R) Xeon(R) 6975P-C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](github-intel/report.md) |
| cppgm | Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](github-intel/self-build.md) |
| index-cpp | Intel | Intel(R) Xeon(R) 6975P-C | [`68bc9028a`](https://github.com/urustc/urustc/commit/68bc9028afd923c4b448d6972bd7e06242006911) | 2026-12-27T11:18:45Z | 176 commits (stale badge) | [Results](index-cpp/github-intel/report.md) |
| simdjson | Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](simdjson/github-intel/report.md) |
| godot | Intel | Intel(R) Xeon(R) 6975P-C | [`0eaa909ab`](https://github.com/urustc/urustc/commit/0eaa909ab45cd8c74b4adc90aba399f2b4eb34dd) | 2026-12-28T17:18:58Z | 40 commits | [Results](godot/github-intel/report.md) |
| boost/o3 | Intel | Intel(R) Xeon(R) 6973P-C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](boost/o3/github-intel/report.md) |
| internal | Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`85cf16510`](https://github.com/urustc/urustc/commit/85cf165105eee76f4e46893aa9568dad063cc159) | 2026-12-28T17:58:17Z | 37 commits | [Results](internal/github-intel/report.md) |
| wasm | Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`0eaa909ab`](https://github.com/urustc/urustc/commit/0eaa909ab45cd8c74b4adc90aba399f2b4eb34dd) | 2026-12-28T17:18:58Z | 40 commits | [Results](wasm/github-intel/report.md) |
| wasm-selfbuild | Intel | Intel(R) Xeon(R) 6975P-C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](wasm-selfbuild/github-intel/report.md) |
| rust-self-build | Intel | Intel(R) Xeon(R) 6975P-C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](rust-self-build/github-intel/report.md) |
| rust-codegen | Intel | Intel(R) Xeon(R) 6975P-C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](rust-codegen/github-intel/report.md) |
| rust-std | Intel | Intel(R) Xeon(R) 6975P-C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](rust-std/github-intel/report.md) |
| rust-crates | Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](rust-crates/github-intel/report.md) |
| rust-runtime | Intel | Intel(R) Xeon(R) 6973P-C | [`85cf16510`](https://github.com/urustc/urustc/commit/85cf165105eee76f4e46893aa9568dad063cc159) | 2026-12-28T17:58:17Z | 37 commits | [Results](rust-runtime/github-intel/report.md) |
| rust-wasm | Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](rust-wasm/github-intel/report.md) |
| Backend performance | x86-64 | Intel(R) Xeon(R) 6975P-C | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](backend/x86_64-linux-gnu/report.md) |
| Backend performance | WASI | AMD EPYC 9V74 80-Core Processor | [`7acb7850c`](https://github.com/urustc/urustc/commit/7acb7850c23494116f6b41d0134ea4567229e447) | 2026-12-28T23:47:34Z | 1 commits | [Results](backend/wasm32-wasip1/report.md) |
