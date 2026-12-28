#include <stdint.h>
#include <stdio.h>

struct frame { double left, top, right, bottom; };
struct report { uint64_t area, calls, failed; };

struct frame frame_grow(struct frame frame, double by);
struct report frame_report(struct frame frame, uint64_t parts);
uint64_t frame_calls_elsewhere(void);

static void show(struct report report) {
    printf("%lu %lu %lu\n", report.area, report.calls, report.failed);
}

int main(void) {
    struct frame frame = frame_grow((struct frame){1, 2, 3, 4}, 1.5);
    printf("%.1f %.1f %.1f %.1f\n", frame.left, frame.top, frame.right, frame.bottom);
    show(frame_report(frame, 5));
    show(frame_report(frame, 0));
    printf("%lu\n", frame_calls_elsewhere());
    return 0;
}
