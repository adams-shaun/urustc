#include <stdio.h>

int idle_minutes(void);
int inside_twice(int n);
int wrapped(int n);

int main(void) {
    printf("%d %d %d\n", inside_twice(4), wrapped(4), idle_minutes());
    return 0;
}
