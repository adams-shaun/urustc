# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.493s | 3.543× | 3.781× | 2.289s | 1.098× | 0.948× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 124.354s | 5.574× | 5.184× | 0.173s | 1.119× | 1.115× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 100.996s | 5.795× | 4.239× | 1.986s | 1.011× | 1.018× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.073s | 3.062× | 3.232× | 0.053s | 1.027× | 0.980× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.985s | 2.894× | 3.321× | 0.248s | 1.093× | 1.039× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 59.591s | 7.126× | 4.858× | 1.918s | 0.947× | 1.131× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.197s | 5.791× | 3.607× | 0.250s | 1.111× | 1.076× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 12.126s | 2.611× | 2.979× | 0.012s | 1.113× | 1.043× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.110s | 3.084× | 3.067× | 0.049s | 1.099× | 0.959× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.276s | 3.261× | 3.194× | 0.045s | 1.138× | 0.973× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 28.380s | 3.126× | 3.514× | 0.189s | 1.057× | 0.983× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.620s | 4.148× | 4.091× | 0.009s | 1.204× | 1.013× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 29.528s | 5.628× | 4.321× | 0.085s | 1.034× | 0.897× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 29.586s | 3.410× | 5.604× | 0.229s | 1.062× | 0.905× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.148s | 3.875× | 3.383× | 0.135s | 1.070× | 0.881× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 33.293s | 3.213× | 4.188× | 0.070s | 1.094× | 0.859× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 60.119s | 5.188× | 4.128× | 0.113s | 1.128× | 0.896× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.028× | 1.024×, 1.032× | 0.998× |
| clang | 1.030× | 1.029×, 1.031× | 1.000× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1364 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52654266994).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52654266994)
