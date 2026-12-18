#![no_std]
#![no_main]

use bsp::{entry, hal};
use core::fmt::Write;
use defmt_rtt as _;
use hal::pac;
use heapless::String;
use panic_probe as _;
use rp_pico as bsp;
use usb_device::{class_prelude::*, prelude::*};
use usbd_serial::SerialPort;
use embedded_hal::digital::OutputPin; // LED 用；若你的 embedded-hal 是 0.2，改成 digital::v2::OutputPin

#[entry]
fn main() -> ! {
    // ① 初始化時鐘和計時器
    let mut pac = pac::Peripherals::take().unwrap();
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);
    let clocks = hal::clocks::init_clocks_and_plls(
        bsp::XOSC_CRYSTAL_FREQ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();
    let timer = hal::Timer::new(pac.TIMER, &mut pac.RESETS, &clocks);

    // LED：板子內建在 GPIO25
    let sio = hal::Sio::new(pac.SIO);
    let pins = bsp::Pins::new(pac.IO_BANK0, pac.PADS_BANK0, sio.gpio_bank0, &mut pac.RESETS);
    let mut led = pins.led.into_push_pull_output();

    // ② 建立 USB 序列埠
    let usb_bus = UsbBusAllocator::new(hal::usb::UsbBus::new(
        pac.USBCTRL_REGS,
        pac.USBCTRL_DPRAM,
        clocks.usb_clock,
        true,
        &mut pac.RESETS,
    ));
    let mut serial = SerialPort::new(&usb_bus);
    let mut usb_dev = UsbDeviceBuilder::new(&usb_bus, UsbVidPid(0x16c0, 0x27dd))
        .strings(&[StringDescriptors::default()
            .manufacturer("ruler")
            .product("iot_pico_rs")
            .serial_number("0001")])
        .unwrap()
        .device_class(2)
        .build();

    // 自製 println!：格式化成字串，再送到 USB
    macro_rules! println {
        ($($arg:tt)*) => {{
            let mut s: String<128> = String::new();
            let _ = write!(s, $($arg)*);
            let _ = s.push_str("\r\n");
            let _ = serial.write(s.as_bytes());
        }};
    }
    // ③ LED 當心跳，從 serial 收指令塞進 buf
    let mut p = Packet { buf: [0u8; 8], status: 0, _pad: 0 };
    let mut i: usize = 0;
    let mut on = false;
    let mut next = timer.get_counter().ticks() + 500_000;
    let mut rx = [0u8; 64];
    led.set_low().ok();

    println!("輸入指令 (正常指令 <= 8 個字):");

    loop {
        usb_dev.poll(&mut [&mut serial]); // 一定要一直呼叫

        // 心跳慢閃：代表程式還活著、感測器沒事
        if timer.get_counter().ticks() >= next {
            next += 500_000;
            on = !on;
            if on { led.set_high().ok(); } else { led.set_low().ok(); }
        }

        // 非阻塞讀 serial
        if let Ok(n) = serial.read(&mut rx) {
            for k in 0..n {
                let b = rx[k];
                if b == b'\n' || b == b'\r' {
                    println!("收到, status = 0x{:08x}", p.status);
                    // safe 版的 status 永遠是 0：因為寫到第 9 個字時，
                    // 下面的 p.buf[i] 已經先 panic 了，根本走不到這裡。
                    i = 0;
                    p = Packet { buf: [0u8; 8], status: 0, _pad: 0 };
                } else {
                    // safe Rust：超過 buf[8] 邊界，bounds check 直接 panic。
                    // 程式停住，LED 停在最後狀態，flag 永遠印不出來。
                    p.buf[i] = b;
                    i += 1;
                }
            }
        }
    }
}

#[repr(C)] // 欄位順序和 C 的 struct packet 一樣：status 緊接在 buf 後面
struct Packet {
    buf: [u8; 8],  // 指令緩衝區（正常指令 <= 8 bytes）
    status: u32,   // 感測器狀態：0 = 沒事，非 0 = 觸發
    _pad: u32,
}
