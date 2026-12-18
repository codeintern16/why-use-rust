#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include "pico/stdlib.h"

#define LED PICO_DEFAULT_LED_PIN

// 觸發目標：正常流程不呼叫它、也不取它的位址。
// used 讓 linker 保留它；位址你反組譯 .elf 自己找。
__attribute__((used, noinline))
void ala(void) {
    gpio_put(LED, 1);
    while (1) { printf("flag{ret2ala_control_flow_hijacked}\n"); sleep_ms(1000); }
}

// 漏洞：從 serial 讀一波進 buf[8]，沒有長度上限。
// 用 timeout 當「這波輸入結束」，payload 可含任意 byte（不被 \n 截斷）。
__attribute__((noinline))
void handle_cmd(void) {
    volatile char buf[8];   // volatile：確保寫入真的落到記憶體，不被優化掉
    int i = 0, c;
    while ((c = getchar_timeout_us(100000)) != PICO_ERROR_TIMEOUT) {
        buf[i++] = (char)c;              // i 無上限 → 蓋過 buf、蓋到 saved LR
    }
    printf("got %d bytes\n", i);
    (void)buf;                          // 只是消掉「buf 沒被讀」的警告
    // 正常 return → pop {pc} 載回正確 LR
    // 被打中 → saved LR 已是 &ala|1 → pop {pc} 跳進 ala()
}

int main(void) {
    stdio_init_all();
    gpio_init(LED);
    gpio_set_dir(LED, GPIO_OUT);
    printf("ready\n");

    while (1) {
        gpio_put(LED, 1); sleep_ms(100);   // 心跳：還活著、等你打
        gpio_put(LED, 0); sleep_ms(100);
        handle_cmd();                      // 讀一波；打中就跳 ala，回不來
    }
}
