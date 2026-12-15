#include <stdio.h>

int main(void) {
    volatile int *p = NULL;   // volatile 很重要
    int x = *p;
    printf("x = 0x%08x\n", x);
    return 0;
}
