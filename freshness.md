# Benchmark measurement age

Compared with main [`42e8d622e`](https://github.com/urustc/urustc/commit/42e8d622e1e56249f513ef5869c2fdfe64e2f1a9).

An asterisk marks a result at least 10 commits behind main, or outside its history. A gray `stale` badge replaces the speedup at 100 commits behind main. Commit distance includes documentation and workflow changes; it does not establish a performance change. Missing measurements remain `n/m`. The metric value and its performance color are retained.

| Workload | Host | CPU | Measured commit | Commit date (UTC) | Age | Results |
|---|---|---|---|---|---|---|
| Public programs | EPYC | AMD EPYC 9V74 80-Core Processor | [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) | 2026-12-26T22:33:32Z | 38 commits | [Results](epyc/report.md) |
| cppgm | EPYC | AMD EPYC 7763 64-Core Processor | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](epyc/self-build.md) |
| index-cpp | EPYC | AMD EPYC 9V45 96-Core Processor | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](index-cpp/epyc/report.md) |
| simdjson | EPYC | AMD EPYC 7763 64-Core Processor | [`2b1a413ea`](https://github.com/urustc/urustc/commit/2b1a413ea592a60797be842811b3263e8b78e471) | 2026-12-26T21:29:22Z | 45 commits | [Results](simdjson/epyc/report.md) |
| godot | EPYC | AMD EPYC 9V45 96-Core Processor | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](godot/epyc/report.md) |
| boost/o3 | EPYC | AMD EPYC 7763 64-Core Processor | [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) | 2026-12-26T22:33:32Z | 38 commits | [Results](boost/o3/epyc/report.md) |
| internal | EPYC | AMD EPYC 9V74 80-Core Processor | [`42e8d622e`](https://github.com/urustc/urustc/commit/42e8d622e1e56249f513ef5869c2fdfe64e2f1a9) | 2026-12-27T08:02:49Z | 0 commits | [Results](internal/epyc/report.md) |
| wasm | EPYC | AMD EPYC 9V74 80-Core Processor | [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) | 2026-12-26T22:33:32Z | 38 commits | [Results](wasm/epyc/report.md) |
| wasm-selfbuild | EPYC | AMD EPYC 9V45 96-Core Processor | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](wasm-selfbuild/epyc/report.md) |
| rust-self-build | EPYC | AMD EPYC 9V45 96-Core Processor | [`2e7dce15e`](https://github.com/urustc/urustc/commit/2e7dce15e3a4d46179119d5de6fefdd3a8e6dd1f) | 2026-12-24T09:26:37Z | 217 commits (stale badge) | [Results](rust-self-build/epyc/report.md) |
| rust-codegen | EPYC | AMD EPYC 9V45 96-Core Processor | [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) | 2026-12-26T22:33:32Z | 38 commits | [Results](rust-codegen/epyc/report.md) |
| rust-std | EPYC | AMD EPYC 9V45 96-Core Processor | [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) | 2026-12-26T22:33:32Z | 38 commits | [Results](rust-std/epyc/report.md) |
| rust-crates | EPYC | AMD EPYC 9V45 96-Core Processor | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](rust-crates/epyc/report.md) |
| rust-runtime | EPYC | AMD EPYC 9V74 80-Core Processor | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](rust-runtime/epyc/report.md) |
| rust-wasm | EPYC | AMD EPYC 7763 64-Core Processor | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](rust-wasm/epyc/report.md) |
| Public programs | Intel | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](github-intel/report.md) |
| cppgm | Intel | Intel(R) Xeon(R) 6975P-C | [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) | 2026-12-26T22:33:32Z | 38 commits | [Results](github-intel/self-build.md) |
| index-cpp | Intel | Intel(R) Xeon(R) 6975P-C | [`2b1a413ea`](https://github.com/urustc/urustc/commit/2b1a413ea592a60797be842811b3263e8b78e471) | 2026-12-26T21:29:22Z | 45 commits | [Results](index-cpp/github-intel/report.md) |
| simdjson | Intel | Intel(R) Xeon(R) 6975P-C | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](simdjson/github-intel/report.md) |
| godot | Intel | Intel(R) Xeon(R) 6975P-C | [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) | 2026-12-26T22:33:32Z | 38 commits | [Results](godot/github-intel/report.md) |
| boost/o3 | Intel | Intel(R) Xeon(R) 6973P-C | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](boost/o3/github-intel/report.md) |
| internal | Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) | 2026-12-26T22:33:32Z | 38 commits | [Results](internal/github-intel/report.md) |
| wasm | Intel | Intel(R) Xeon(R) 6973P-C | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](wasm/github-intel/report.md) |
| wasm-selfbuild | Intel | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`bba775538`](https://github.com/urustc/urustc/commit/bba7755388487c5b67c5098b65f56a3eace2b669) | 2026-12-26T20:15:46Z | 46 commits | [Results](wasm-selfbuild/github-intel/report.md) |
| rust-self-build | Intel | Intel(R) Xeon(R) 6975P-C | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](rust-self-build/github-intel/report.md) |
| rust-codegen | Intel | Intel(R) Xeon(R) 6975P-C | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](rust-codegen/github-intel/report.md) |
| rust-std | Intel | Intel(R) Xeon(R) 6973P-C | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](rust-std/github-intel/report.md) |
| rust-crates | Intel | Intel(R) Xeon(R) 6975P-C | [`2b1a413ea`](https://github.com/urustc/urustc/commit/2b1a413ea592a60797be842811b3263e8b78e471) | 2026-12-26T21:29:22Z | 45 commits | [Results](rust-crates/github-intel/report.md) |
| rust-runtime | Intel | INTEL(R) XEON(R) PLATINUM 8573C | [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) | 2026-12-26T22:33:32Z | 38 commits | [Results](rust-runtime/github-intel/report.md) |
| rust-wasm | Intel | Intel(R) Xeon(R) 6975P-C | [`0c4a0141f`](https://github.com/urustc/urustc/commit/0c4a0141ff667d5894e148d70b431c5af28f1f48) | 2026-12-26T22:33:32Z | 38 commits | [Results](rust-wasm/github-intel/report.md) |
| Backend performance | x86-64 | Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](backend/x86_64-linux-gnu/report.md) |
| Backend performance | WASI | Intel(R) Xeon(R) 6973P-C | [`dd2aa5ce8`](https://github.com/urustc/urustc/commit/dd2aa5ce8f70f5ab30d7f8468790314a39af1058) | 2026-12-27T06:01:46Z | 3 commits | [Results](backend/wasm32-wasip1/report.md) |
