#include <stdio.h>

extern int meter_limit, meter_readings[3];
extern const int *const panel_reading;
int meter_within(int n);
int panel_check(int n);
int panel_read(int more);
int panel_is_check(int (*check)(int));

int main(void) {
    printf("%d\n", panel_check(12));
    meter_limit = 20;
    printf("%d %d\n", panel_check(12), meter_within(20));
    meter_readings[2] = 100;
    printf("%d\n", panel_read(7));
    printf("%d %d\n", meter_readings[2], panel_reading == &meter_readings[1]);
    printf("%d\n", panel_is_check(meter_within));
    return 0;
}
