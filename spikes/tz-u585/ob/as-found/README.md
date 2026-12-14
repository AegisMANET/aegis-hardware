# B-U585I-IOT02A as found, 2026-12-11 (before route A tz-on)

Read-only hot-plug reads (`STM32_Programmer_CLI -c port=SWD mode=HOTPLUG -u`)
via the secure alias, kept on the Mac Studio only (git-ignored, 1 MB each):

| File | Range | sha256 | Content |
| --- | --- | --- | --- |
| bank1-secure-alias.bin | 0x0C000000-0x0C0FFFFF | 1dcf8d00af208cb37b6a79580c73b1d3430d445b9be0457dde7d48640ef99c23 | 296,269 non-0xFF bytes: Zephyr + TF-M build ("Beginning TF-M provisioning", trustedfirmware.org, Zephyr STM32 drivers incl. flash_stm32_ospi) |
| bank2-secure-alias.bin | 0x0C100000-0x0C1FFFFF | f5fb04aa5b882706b9309e885f19477261336ef76a150c3b4d3489dfac3953ec | blank (all 0xFF) |

Option bytes as found: `../0-as-found.txt` (TZEN=1, RDP 0xAA, BOOT_LOCK 0,
no HDP/WRP, SECBOOTADD0 0x180030 = 0x0C001800, which is blank flash in this
dump; SECWM1 and SECWM2 both 0x00-0x7F, i.e. the whole flash secure).
