# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 41.727s | 3.396× | 3.624× | 2.247s | 1.099× | 0.960× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 121.291s | 5.633× | 5.153× | 0.178s | 1.092× | 1.026× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 97.630s | 5.966× | 4.252× | 1.663s | 1.020× | 1.025× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.087s | 3.049× | 3.141× | 0.052s | 1.025× | 0.937× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 51.990s | 2.809× | 3.205× | 0.261s | 1.006× | 0.926× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 58.283s | 7.041× | 4.866× | 1.885s | 0.924× | 1.136× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.982s | 5.472× | 3.581× | 0.263s | 1.002× | 1.039× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.468s | 2.495× | 3.027× | 0.012s | 1.034× | 1.078× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.196s | 2.977× | 3.222× | 0.053s | 0.973× | 0.987× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.694s | 3.117× | 3.266× | 0.049s | 0.970× | 0.976× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 29.343s | 2.939× | 3.558× | 0.201s | 0.962× | 0.994× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.948s | 3.880× | 4.178× | 0.010s | 0.957× | 1.037× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 28.545s | 5.597× | 4.909× | 0.085s | 0.973× | 1.029× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.608s | 3.348× | 5.988× | 0.229s | 1.029× | 1.096× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.146s | 3.768× | 3.650× | 0.135s | 1.000× | 1.059× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 33.625s | 3.077× | 4.540× | 0.071s | 0.977× | 1.042× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 58.722s | 5.203× | 4.568× | 0.112s | 1.097× | 1.063× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.026× | 1.024×, 1.027× | 0.997× |
| clang | 1.042× | 1.044×, 1.039× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52422796166).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52422796166)
