#include <stdio.h>
#include <stdint.h>
#include "pico/stdlib.h"

int main(void) {
    stdio_init_all();

    volatile uintptr_t addr = 0;
    int x = *(volatile int *)addr;

    while (1) {
        printf("x = 0x%08x, still running\n", x);
        sleep_ms(1000);
    }
}
