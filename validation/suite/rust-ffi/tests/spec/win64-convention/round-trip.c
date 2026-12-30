#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>

#define WIN64 __attribute__((ms_abi))

struct single { float value; };
struct triple { float x, y, z; };
struct bytes { uint8_t a, b, c; };
struct word { uint16_t low, high; };
struct pair { uint64_t first, second; };

WIN64 double host_scalars(int8_t a, double b, uint32_t c, float d, int64_t e, double f, uint16_t g) {
    return a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6 + g * 7;
}

WIN64 struct triple host_objects(struct single a, struct triple b, struct bytes c, struct word d,
                                 struct pair e, struct single f) {
    b.x += a.value + c.a + d.low;
    b.y += c.b + d.high + e.first;
    b.z += c.c + e.second + f.value;
    return b;
}

WIN64 struct word host_small(struct word a) {
    return (struct word){ a.high, a.low };
}

WIN64 double host_sum(int count, ...) {
    __builtin_ms_va_list arguments;
    __builtin_ms_va_start(arguments, count);
    double sum = 0;
    for (int i = 0; i < count; i++) {
        sum += va_arg(arguments, int);
        sum += va_arg(arguments, double);
    }
    __builtin_ms_va_end(arguments);
    return sum;
}

void report(double scalars, struct triple objects, struct word small, double sum) {
    printf("%.2f | %.1f %.1f %.1f | %d %d | %.2f\n", scalars, objects.x, objects.y, objects.z,
           small.low, small.high, sum);
}

extern WIN64 double rust_scalars(int8_t a, double b, uint32_t c, float d, int64_t e, double f, uint16_t g);
extern WIN64 struct triple rust_objects(struct single a, struct triple b, struct bytes c, struct word d,
                                        struct pair e, struct single f);
extern WIN64 struct word rust_small(struct word a);
extern WIN64 uint64_t rust_callback(WIN64 uint64_t (*callback)(uint64_t, struct pair, double), uint64_t a);

static WIN64 uint64_t callback(uint64_t a, struct pair b, double c) {
    return a + b.first * 10 + b.second * 100 + (uint64_t)(c * 1000);
}

void check_exports(void) {
    const struct pair pair = { 5, 6 };
    const double scalars = rust_scalars(-1, 2.5, 3, 4.5f, 5, 6.5, 7);
    const struct triple objects = rust_objects((struct single){ 0.5f }, (struct triple){ 1, 2, 3 },
                                               (struct bytes){ 1, 2, 3 }, (struct word){ 10, 20 }, pair,
                                               (struct single){ 1.5f });
    report(scalars, objects, rust_small((struct word){ 8, 9 }), 0);
    printf("%d %d %llu\n", (int)pair.first, (int)pair.second, (unsigned long long)rust_callback(callback, 1));
}
