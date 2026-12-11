#![no_std]
#![no_main]

use cortex_m::peripheral::SCB;
use cortex_m_rt::{ExceptionFrame, exception};
use defmt::info;
use embassy_executor::Spawner;
use embassy_stm32::exti::InterruptHandler;
use embassy_stm32::{
    Config, bind_interrupts, dma, interrupt,
    peripherals::{self},
};
use {defmt_rtt as _, panic_probe as _};
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::exti::ExtiInput;
use embassy_stm32::gpio::Pull;
use embassy_futures::select::{select, Either};

bind_interrupts!(struct ExtiIrqs {
    EXTI9_5 => InterruptHandler<interrupt::typelevel::EXTI9_5>;
    EXTI15_10 => InterruptHandler<interrupt::typelevel::EXTI15_10>;
});

bind_interrupts!(struct I2cIrqs {
    DMA1_STREAM2 => dma::InterruptHandler<peripherals::DMA1_CH2>;
    DMA1_STREAM7 => dma::InterruptHandler<peripherals::DMA1_CH7>;
    I2C2_EV => embassy_stm32::i2c::EventInterruptHandler<peripherals::I2C2>;
    I2C2_ER => embassy_stm32::i2c::ErrorInterruptHandler<peripherals::I2C2>;
});

bind_interrupts!(struct AdcIrqs {
    DMA2_STREAM0 => dma::InterruptHandler<peripherals::DMA2_CH0>;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // Create a config for STM32F4
    let config = Config::default();

    // intialize peripherals
    let p = embassy_stm32::init(config);

    // *** FIRMWARE LAUNCHPAD: START HERE! ***
    info!("Welcome to Firmware Launchpad!");

    let mut enable_led = Output::new(p.PC8, Level::Low, Speed::Low);
    let mut speedometer_led = Output::new(p.PC9, Level::Low, Speed::Low);

    let mut drive_button = ExtiInput::new(
    p.PA8,
    p.EXTI8,
    Pull::Up,
    ExtiIrqs,
    );

    let mut brake_button = ExtiInput::new(
    p.PA9,
    p.EXTI9,
    Pull::Up,
    ExtiIrqs,
    );

    // Init IWDG

    // Loop for petting IWDG
    loop {
    match select(
        drive_button.wait_for_falling_edge(),
        brake_button.wait_for_falling_edge(),
    )
    .await
    {
        Either::First(()) => {
            enable_led.toggle();
            info!("Drive button pressed");
        }
        Either::Second(()) => {
            speedometer_led.toggle();
            info!("Brake button pressed");
        }
    }
}
}

#[exception]
unsafe fn HardFault(_info: &ExceptionFrame) -> ! {
    SCB::sys_reset(); // reset STM
}
