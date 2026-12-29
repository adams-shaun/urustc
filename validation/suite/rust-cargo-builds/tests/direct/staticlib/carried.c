#include <stdio.h>

int shown_twice(int n);
int shown_objects(void);

int main(void) {
    printf("%d %d\n", shown_twice(5), shown_objects());
    return 0;
}
