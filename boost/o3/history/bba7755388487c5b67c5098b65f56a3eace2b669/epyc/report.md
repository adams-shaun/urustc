# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 69.048s | 3.115× | 4.048× | 3.239s | 1.087× | 0.953× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 206.550s | 4.840× | 5.529× | 0.281s | 1.074× | 1.084× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 142.215s | 5.823× | 4.862× | 2.560s | 0.973× | 1.014× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 11.893s | 2.819× | 3.721× | 0.078s | 1.060× | 1.069× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 87.263s | 2.626× | 3.623× | 0.390s | 1.046× | 1.015× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 89.245s | 6.363× | 5.408× | 3.122s | 0.915× | 1.191× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 59.903s | 5.183× | 4.086× | 0.394s | 1.045× | 1.128× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 21.349s | 2.349× | 3.355× | 0.018s | 1.011× | 1.165× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.811s | 2.827× | 3.625× | 0.078s | 0.998× | 1.033× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 19.217s | 2.892× | 3.592× | 0.084s | 1.009× | 1.026× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 50.095s | 2.809× | 4.063× | 0.323s | 0.971× | 0.951× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 19.473s | 3.756× | 4.461× | 0.016s | 1.002× | 0.994× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 45.822s | 5.026× | 4.896× | 0.166s | 0.943× | 0.962× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 53.274s | 3.209× | 6.662× | 0.351s | 1.032× | 1.073× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 23.727s | 3.569× | 4.071× | 0.182s | 1.035× | 1.004× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 54.384s | 3.003× | 4.962× | 0.108s | 1.022× | 1.025× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 91.634s | 4.862× | 4.753× | 0.193s | 1.137× | 0.994× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.020× | 1.018×, 1.022× | 0.992× |
| clang | 1.020× | 1.020×, 1.019× | 0.998× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52006526969).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52006526969)
