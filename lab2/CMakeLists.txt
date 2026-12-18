cmake_minimum_required(VERSION 3.13)


include(pico_sdk_import.cmake)

project(overflow_pico C CXX ASM)
set(CMAKE_C_STANDARD 11)
set(CMAKE_CXX_STANDARD 17)

# gdb 要看得到變數：用 Debug build (-O0 -g)
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Debug)
endif()

pico_sdk_init()

add_executable(overflow_pico overflow_pico.cpp)

target_link_libraries(overflow_pico pico_stdlib)

# serial 走 USB (Wokwi 的 serial monitor 看得到)
pico_enable_stdio_usb(overflow_pico 1)
pico_enable_stdio_uart(overflow_pico 0)

pico_add_extra_outputs(overflow_pico)   # 產生 .uf2 和 .elf
