use embassy_stm32::{
    eth::{Ethernet, GenericPhy},
    peripherals::ETH,
};

pub type Device = Ethernet<'static, ETH, GenericPhy>;

#[embassy_executor::task]
pub async fn net_task(mut runner: embassy_net::Runner<'static, Device>) -> ! {
    runner.run().await
}
