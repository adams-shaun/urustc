# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.350s | 3.444× | 3.811× | 2.293s | 1.103× | 0.947× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 119.816s | 5.680× | 5.381× | 0.174s | 1.040× | 1.138× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 96.949s | 5.926× | 4.431× | 1.945s | 1.018× | 1.041× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 6.834s | 3.079× | 3.367× | 0.051s | 1.052× | 1.032× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 49.737s | 2.880× | 3.416× | 0.247s | 1.014× | 1.049× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 56.812s | 7.235× | 5.085× | 1.915s | 0.899× | 1.162× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 35.404s | 5.799× | 3.747× | 0.249s | 1.057× | 1.168× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 11.561s | 2.653× | 3.193× | 0.011s | 1.010× | 1.160× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 7.520s | 3.205× | 3.373× | 0.048s | 1.021× | 1.070× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 10.866s | 3.283× | 3.403× | 0.045s | 1.053× | 1.042× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 27.327s | 3.174× | 3.706× | 0.187s | 1.043× | 1.054× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.077s | 4.293× | 4.345× | 0.009s | 1.227× | 1.109× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 26.835s | 6.052× | 5.038× | 0.080s | 1.053× | 1.023× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 28.072s | 3.514× | 6.062× | 0.215s | 1.077× | 1.114× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 13.340s | 4.053× | 3.697× | 0.127s | 1.066× | 1.041× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 31.645s | 3.283× | 4.525× | 0.067s | 1.034× | 0.994× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 56.897s | 5.374× | 4.534× | 0.109s | 1.106× | 1.021× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.032× | 1.030×, 1.033× | 0.999× |
| clang | 1.047× | 1.047×, 1.046× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52360571449).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52360571449)
