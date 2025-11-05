# environment-monitor

TODO this was previously air-gradient-pro-v2

This will be my next revision of https://github.com/jonlamb-gh/air-gradient-pro-rs

Switching from RTICv1 to embassy

STM32F407ZGT6

datasheet: https://www.st.com/resource/en/datasheet/dm00037051.pdf
refman: https://www.st.com/resource/en/reference_manual/rm0090-stm32f405415-stm32f407417-stm32f427437-and-stm32f429439-advanced-armbased-32bit-mcus-stmicroelectronics.pdf
progman: https://www.st.com/resource/en/programming_manual/pm0214-stm32-cortexm4-mcus-and-mpus-programming-manual-stmicroelectronics.pdf
errata: https://www.st.com/resource/en/errata_sheet/es0182-stm32f405407xx-and-stm32f415417xx-device-errata-stmicroelectronics.pdf


hw:
* STM32F407ZGTx ([olimex STM32-E407](https://www.olimex.com/Products/ARM/ST/STM32-E407/open-source-hardware) for now)
* PMS5003
  - 5V on pin 1, GND pin 2, TX_1_PMS (-> PMS RX) pin 4, RX_1_PMS (-> PMS TX) pin 5
  - 3.3V logic level
* SGP41
  - 3.3V
* SHT40
  - 3.3V
* SenseAir S8
  - 5V on pin 1, GND pin 2, TX_2_PMS (-> S8 RX) pin 4, RX_2_PMS (-> S8 TX) pin 5
  - TODO figure out the RX/TX direction

current setup:
* S8 on USART3 PD9 rx, PD8 tx
* PMS on USART2 PD6 rx (blue), PD5 tx (green)
* SHT40 and SGP41 on I2C2 PF1 (blue), PF0 (green)
* bootloader logger TX on USART6 PC6

added
* I2C1 is wired up to UEXT PB8/PB9
  - SGP41 on I2C1 (has on-board pull-ups)
    * PB9 SDA, PB8 SCL
  - SHT40 on I2C2 + LTC4311
    * PF0 SDA, PF1 SCL


TODO
* get renode stuff working
* update my driver forks to use defmt
* remove unused deps in Cargo.toml, copied from example
* doc `DEF_LOG`, currently in .cargo/config
* rename `AIR_GRADIENT_` env vars to `ENVMON_`

## TODO

https://www.olimex.com/Products/ARM/ST/STM32-E407/open-source-hardware

https://docs.embassy.dev/embassy-stm32/git/stm32f407zg/index.html

list PoE extractor in hw/bom table, only for outside box
