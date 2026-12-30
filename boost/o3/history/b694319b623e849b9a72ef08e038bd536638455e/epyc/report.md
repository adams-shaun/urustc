# Boost compilation and test execution

Boost 1.92.0, 17 C++11 suites (1,818 declarations). Ratios are reference / cppgm, higher is better.

Compilation counts child CPU of C++ test compilations, including expected rejections. It excludes configuration probes, library dependencies, C, linking and B2. Test execution includes process startup and the GDB integration test; it is correctness-test timing, not an application benchmark. The debugger source has identical volatile breakpoint anchors for all compilers; MPL and TypeTraits test enums use fixed underlying types for their -1 probes. Original test oracles are retained. Compile timings use one clean campaign per compiler; small differences need repeats.

| Suite | Declarations | Compile CPU cppgm | GCC | Clang | Test CPU cppgm | GCC | Clang |
|---|---:|---:|---:|---:|---:|---:|---:|
| [libs/accumulators/test](suites/libs-accumulators-test.md) | 49 | 68.770s | 2.996× | 3.325× | 3.181s | 1.070× | 0.920× |
| [libs/asio/test](suites/libs-asio-test.md) | 295 | 212.021s | 4.522× | 4.370× | 0.340s | 0.999× | 0.978× |
| [libs/container/test](suites/libs-container-test.md) | 89 | 140.468s | 5.576× | 4.113× | 2.533s | 0.927× | 0.957× |
| [libs/function/test](suites/libs-function-test.md) | 49 | 12.038s | 2.614× | 2.798× | 0.097s | 0.985× | 0.898× |
| [libs/fusion/test](suites/libs-fusion-test.md) | 221 | 84.876s | 2.530× | 2.945× | 0.458s | 1.021× | 0.921× |
| [libs/json/test](suites/libs-json-test.md) | 50 | 87.249s | 6.701× | 4.719× | 2.696s | 0.909× | 1.022× |
| [libs/mp11/test](suites/libs-mp11-test.md) | 234 | 57.937s | 4.964× | 3.384× | 0.452s | 1.041× | 1.061× |
| [libs/mpl/test](suites/libs-mpl-test.md) | 99 | 20.334s | 2.273× | 2.820× | 0.020s | 1.039× | 1.200× |
| [libs/optional/test](suites/libs-optional-test.md) | 74 | 13.381s | 2.682× | 2.913× | 0.086s | 1.017× | 1.052× |
| [libs/proto/test](suites/libs-proto-test.md) | 23 | 18.847s | 2.773× | 2.911× | 0.088s | 1.065× | 1.009× |
| [libs/qvm/test](suites/libs-qvm-test.md) | 134 | 50.234s | 2.616× | 3.139× | 0.360s | 0.953× | 0.863× |
| [libs/spirit/repository/test](suites/libs-spirit-repository-test.md) | 8 | 21.422s | 3.473× | 3.540× | 0.019s | 1.014× | 0.905× |
| [libs/type_erasure/test](suites/libs-type_erasure-test.md) | 60 | 47.626s | 5.344× | 4.160× | 0.176s | 0.946× | 0.932× |
| [libs/type_traits/test](suites/libs-type_traits-test.md) | 218 | 50.806s | 3.114× | 5.479× | 0.423s | 0.995× | 0.960× |
| [libs/uuid/test](suites/libs-uuid-test.md) | 80 | 22.851s | 3.497× | 3.293× | 0.201s | 1.050× | 0.942× |
| [libs/variant2/test](suites/libs-variant2-test.md) | 84 | 52.142s | 3.114× | 4.160× | 0.121s | 1.061× | 0.950× |
| [libs/xpressive/test](suites/libs-xpressive-test.md) | 51 | 89.944s | 4.815× | 3.934× | 0.198s | 1.100× | 0.922× |

Performance uses O3 with assertions enabled; the GDB test remains Og and is correctness-only.

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.033× | 1.034×, 1.032× | 0.995× |
| clang | 1.010× | 1.010×, 1.010× | 0.990× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52801906385).

Exact commands, per-test times, native outcomes and toolchain/host identities are retained with the results.

[Shared comparison](standard/summary.md) · [Version-1 records](standard/records.json) · [CI run](https://github.com/urustc/urustc/actions/runs/52801906385)
