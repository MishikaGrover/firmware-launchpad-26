use crate::minicar::VELOCITY_SIGNAL;
use embassy_futures::select::{Either, select};
use embassy_stm32::gpio::Output;
use embassy_time::{Duration, Timer};

#[embassy_executor::task]
pub async fn led_task(mut enable_led: Output<'static>, mut spedometer_led: Output<'static>) {
    let mut velocity = 0;

    loop {
        if velocity == 0 {
            enable_led.set_low();
            spedometer_led.set_low();

            velocity = VELOCITY_SIGNAL.wait().await;
        } else {
            enable_led.set_high();

            let interval = match velocity.abs() {
                0..25 => 2500,
                25..50 => 2000,
                50..75 => 1000,
                _ => 500,
            };

            match select(
                VELOCITY_SIGNAL.wait(),
                Timer::after(Duration::from_millis(interval)),
            )
            .await
            {
                Either::First(new_velocity) => {
                    velocity = new_velocity;
                }
                Either::Second(()) => {
                    spedometer_led.toggle();
                }
            }
        }
    }
}
