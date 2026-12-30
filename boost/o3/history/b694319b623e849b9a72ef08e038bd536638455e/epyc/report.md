# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 50.262s | 3.195× | 3.732× | 2.584s | 1.146× | 0.956× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 149.377s | 4.962× | 5.040× | 0.240s | 1.060× | 1.030× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 105.085s | 5.829× | 4.534× | 2.272s | 0.850× | 0.892× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 8.590s | 2.805× | 3.373× | 0.068s | 1.049× | 1.016× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 62.652s | 2.653× | 3.336× | 0.329s | 1.034× | 0.984× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 65.306s | 6.714× | 5.006× | 2.236s | 0.848× | 1.130× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 43.588s | 5.165× | 3.676× | 0.331s | 1.046× | 1.078× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 15.433s | 2.351× | 2.998× | 0.015s | 1.023× | 1.071× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 9.958s | 2.803× | 3.230× | 0.066s | 1.000× | 0.985× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 14.073s | 2.885× | 3.203× | 0.068s | 1.061× | 1.023× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 36.270s | 2.772× | 3.566× | 0.267s | 0.953× | 0.902× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 14.958s | 3.714× | 4.056× | 0.014s | 1.007× | 0.937× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 34.573s | 5.070× | 4.455× | 0.136s | 0.938× | 0.946× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 37.166s | 3.202× | 6.170× | 0.300s | 1.034× | 1.017× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 17.032s | 3.551× | 3.640× | 0.152s | 1.008× | 0.948× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 39.968s | 2.955× | 4.477× | 0.091s | 1.015× | 0.968× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 68.863s | 4.747× | 4.306× | 0.153s | 1.135× | 0.992× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.038× | 1.043×, 1.033× | 1.007× |
| clang | 1.011× | 1.010×, 1.013× | 1.003× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52804612523).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52804612523)
