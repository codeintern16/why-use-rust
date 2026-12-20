#![no_std]
#![no_main]

use bsp::{entry, hal};
use core::fmt::Write;
use defmt_rtt as _;
use embedded_hal::digital::OutputPin;
use hal::pac;
use heapless::String;
use panic_probe as _;
use rp_pico as bsp;
use usb_device::{class_prelude::*, prelude::*};
use usbd_serial::SerialPort;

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
    let pins = bsp::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );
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

    // ③ 主迴圈：心跳慢閃，每圈呼叫 handle_cmd() 讀一波輸入
    println!("ready");
    loop {
        led.set_high().ok();
        wait_poll(&mut usb_dev, &mut serial, &timer, 100_000);
        led.set_low().ok();
        wait_poll(&mut usb_dev, &mut serial, &timer, 100_000);

        let n = handle_cmd(&mut usb_dev, &mut serial, &timer);
        println!("got {} bytes", n); // 被打中時 handle_cmd 已 panic，這行不會執行
    }
}
#[inline(never)]
fn handle_cmd(
    usb_dev: &mut UsbDevice<'_, hal::usb::UsbBus>,
    serial: &mut SerialPort<'_, hal::usb::UsbBus>,
    timer: &hal::Timer,
) -> usize {
    let mut buf = [0u8; 8];
    let mut i: usize = 0;
    let mut rx = [0u8; 1];
    let mut last = timer.get_counter().ticks();

    loop {
        usb_dev.poll(&mut [serial]);
        match serial.read(&mut rx) {
            Ok(n) if n >= 1 => {
                buf[i] = rx[0];
                i += 1;
                last = timer.get_counter().ticks();
            }
            _ => {
                if timer.get_counter().ticks() - last > 100_000 {
                    break;
                }
            }
        }
    }
    let _ = &buf;
    i
}
// 等待一段時間，期間持續 poll USB（否則 serial 會斷）
fn wait_poll(
    usb_dev: &mut UsbDevice<'_, hal::usb::UsbBus>,
    serial: &mut SerialPort<'_, hal::usb::UsbBus>,
    timer: &hal::Timer,
    us: u64,
) {
    let t = timer.get_counter().ticks() + us;
    while timer.get_counter().ticks() < t {
        usb_dev.poll(&mut [serial]);
    }
}
#[no_mangle]
#[inline(never)]
pub extern "C" fn ala() -> ! {
    let mut pac = unsafe { pac::Peripherals::steal() };
    let sio = hal::Sio::new(pac.SIO);
    let pins = bsp::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );
    let mut led = pins.led.into_push_pull_output();
    led.set_high().ok();
    loop {
        defmt::info!("flag{{ret2ala_control_flow_hijacked}}");
        for _ in 0..4_000_000 {
            core::hint::spin_loop();
        }
    }
}
