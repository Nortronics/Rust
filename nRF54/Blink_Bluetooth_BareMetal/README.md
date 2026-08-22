# XIAO nRF54LM20A — Bluetooth on Embedded Rust 

Use this flow:

1. Install/open nRF Connect for Mobile.
2. Scan and press Connect beside XIAO nRF54. Do not select Pair/Bond.
3. Open service 7e2a0001-8e22-4541-9d4c-21edae82ed19.
    - blue LED on
4. Write to characteristic 7e2a0002-8e22-4541-9d4c-21edae82ed19:
   - 01 → green LED on
   - 00 → green LED off
If you want it to pair through Android’s normal Bluetooth Settings, the firmware needs security and bond-key storage added separately.

