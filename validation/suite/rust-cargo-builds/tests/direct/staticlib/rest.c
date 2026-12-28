#include <stdio.h>

int idle_minutes(void);
int rest_hours(void);

int main(void) {
    printf("%d minutes, %d hours\n", idle_minutes(), rest_hours());
    return 0;
}
