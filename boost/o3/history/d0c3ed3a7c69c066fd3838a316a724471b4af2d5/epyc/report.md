# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 40.824s | 3.378× | 3.076× | 2.088s | 1.122× | 0.920× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 129.868s | 5.188× | 4.529× | 0.258s | 1.035× | 0.908× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 91.279s | 6.185× | 4.550× | 1.630s | 1.013× | 0.962× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 7.377s | 2.906× | 2.956× | 0.069s | 1.063× | 0.998× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 50.443s | 2.859× | 3.087× | 0.331s | 1.069× | 0.980× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 53.962s | 7.843× | 4.932× | 1.671s | 0.947× | 1.078× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 36.663s | 5.381× | 3.396× | 0.343s | 1.039× | 1.047× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 13.542s | 2.256× | 2.528× | 0.018s | 0.874× | 0.962× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 8.385s | 2.765× | 2.827× | 0.065s | 1.075× | 0.975× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 11.649s | 2.883× | 2.844× | 0.065s | 0.995× | 0.967× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 29.334s | 2.721× | 3.110× | 0.241s | 0.966× | 0.950× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 12.723s | 3.616× | 3.699× | 0.015s | 0.922× | 0.858× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 29.228s | 4.824× | 4.355× | 0.131s | 0.893× | 0.919× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 30.285s | 3.015× | 5.099× | 0.309s | 0.920× | 1.011× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 14.604s | 3.296× | 3.250× | 0.535s | 0.989× | 1.003× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 33.073s | 2.759× | 4.157× | 0.092s | 0.930× | 1.009× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 56.885s | 4.561× | 4.218× | 0.147s | 0.979× | 0.958× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.028× | 1.030×, 1.026× | 1.034× |
| clang | 0.999× | 1.011×, 0.987× | 1.005× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1362 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52429661755).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52429661755)
