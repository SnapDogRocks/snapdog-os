# Changelog

## [0.17.2](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.17.1...snapdog-ctrl-v0.17.2) (2026-12-31)


### Bug Fixes

* **deps:** update zbus and js-yaml for security advisories ([#353](https://github.com/SnapDogRocks/snapdog-os/issues/353)) ([2820f2d](https://github.com/SnapDogRocks/snapdog-os/commit/2820f2de40b7b40f5f84b8409b6a3051ce49202e))

## [0.17.1](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.17.0...snapdog-ctrl-v0.17.1) (2026-12-09)


### Bug Fixes

* **deps:** update serde and serde_json to clear RustSec advisories ([#329](https://github.com/SnapDogRocks/snapdog-os/issues/329)) ([099ca50](https://github.com/SnapDogRocks/snapdog-os/commit/099ca50d8991ec0fd247e3cb99547112ea855c90))

## [0.17.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.16.0...snapdog-ctrl-v0.17.0) (2026-12-06)


### ⚠ BREAKING CHANGES

* **knx:** ETS device mode rejects TOML group addresses, gateway URLs, and disabled ETS persistence. Existing ETS state may require an explicit file migration; follow `docs/knx.md` before updating.

### Features

* **knx:** commission ETS devices with SnapDog 0.38.0 ([#322](https://github.com/SnapDogRocks/snapdog-os/issues/322)) ([cb27503](https://github.com/SnapDogRocks/snapdog-os/commit/cb27503967c83dbf7cf10d56187128e8138203ce))

## [0.16.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.15.1...snapdog-ctrl-v0.16.0) (2026-11-15)


### Features

* **webui:** add svg and ico favicon, apple-touch-icon and web manifest ([#281](https://github.com/SnapDogRocks/snapdog-os/issues/281)) ([fbe5a14](https://github.com/SnapDogRocks/snapdog-os/commit/fbe5a14542ab1adec6e5a5e9ca0b82f611e725ad))

## [0.15.1](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.15.0...snapdog-ctrl-v0.15.1) (2026-11-08)


### Bug Fixes

* **ctrl:** save the server configuration on the data partition, not below /etc ([#262](https://github.com/SnapDogRocks/snapdog-os/issues/262)) ([f56538c](https://github.com/SnapDogRocks/snapdog-os/commit/f56538ca5e9bca1529c07d5eae0e132707f1b711))

## [0.15.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.14.7...snapdog-ctrl-v0.15.0) (2026-11-03)


### Features

* **ctrl:** configure the SnapDog 0.30 listen addresses and group objects ([#240](https://github.com/SnapDogRocks/snapdog-os/issues/240)) ([3aad226](https://github.com/SnapDogRocks/snapdog-os/commit/3aad226add138ffd2f171816c6efc91c0829bd56))


### Bug Fixes

* **ctrl:** validate hostname, timezone and system password input ([#241](https://github.com/SnapDogRocks/snapdog-os/issues/241)) ([06e6d6e](https://github.com/SnapDogRocks/snapdog-os/commit/06e6d6e1b80f6a53b0546cd8ac6af8f8dfd5f8b9))
* **webui:** keep server config paths off the prototype chain ([#243](https://github.com/SnapDogRocks/snapdog-os/issues/243)) ([3e788ac](https://github.com/SnapDogRocks/snapdog-os/commit/3e788acf71f7935be903ad00ddc0a5c726ca2a5c))

## [0.14.7](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.14.6...snapdog-ctrl-v0.14.7) (2026-11-02)


### Bug Fixes

* **ctrl:** keep a list-valued [http].bind when saving the configuration ([#236](https://github.com/SnapDogRocks/snapdog-os/issues/236)) ([f985985](https://github.com/SnapDogRocks/snapdog-os/commit/f985985ccabc0a7b298747b9e17ed68e79e687d6))

## [0.14.6](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.14.5...snapdog-ctrl-v0.14.6) (2026-10-24)


### Bug Fixes

* **deps:** move snapdog-ctrl to zbus 6 (RUSTSEC-2026-0370 to 0372) ([af9ba6c](https://github.com/SnapDogRocks/snapdog-os/commit/af9ba6c40eddca43e370c393bde28bf6ded6a07f))
* **deps:** update the Rust dependencies of snapdog-ctrl and snapdog-update ([af9ba6c](https://github.com/SnapDogRocks/snapdog-os/commit/af9ba6c40eddca43e370c393bde28bf6ded6a07f))
* **deps:** update the WebUI dependencies and resolve the audit findings ([af9ba6c](https://github.com/SnapDogRocks/snapdog-os/commit/af9ba6c40eddca43e370c393bde28bf6ded6a07f))

## [0.14.5](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.14.4...snapdog-ctrl-v0.14.5) (2026-09-21)


### Bug Fixes

* **deps:** qualify dependency updates and patch rustls ([#192](https://github.com/SnapDogRocks/snapdog-os/issues/192)) ([d63504e](https://github.com/SnapDogRocks/snapdog-os/commit/d63504e5c5d7ac4c2a80525c90575c567155fd97))

## [0.14.4](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.14.3...snapdog-ctrl-v0.14.4) (2026-09-12)


### Bug Fixes

* **deps:** qualify dependency updates and harden security checks ([#186](https://github.com/SnapDogRocks/snapdog-os/issues/186)) ([8f8aa30](https://github.com/SnapDogRocks/snapdog-os/commit/8f8aa305d16aa049a106d0adf8a247244b767a69))

## [0.14.3](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.14.2...snapdog-ctrl-v0.14.3) (2026-09-05)


### Bug Fixes

* **ci:** upload all assets before publishing immutable releases ([#172](https://github.com/SnapDogRocks/snapdog-os/issues/172)) ([55020be](https://github.com/SnapDogRocks/snapdog-os/commit/55020be6b35de966d2830e5ae6ffc40ceedc13a8))

## [0.14.2](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.14.1...snapdog-ctrl-v0.14.2) (2026-08-17)


### Bug Fixes

* **webui:** resolve nanoid high-severity audit finding ([#160](https://github.com/SnapDogRocks/snapdog-os/issues/160)) ([a40839c](https://github.com/SnapDogRocks/snapdog-os/commit/a40839ce95d77945a2106e3cff2e6d7eae7c05c8))

## [0.14.1](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.14.0...snapdog-ctrl-v0.14.1) (2026-07-26)


### Bug Fixes

* **deps:** bump postcss to patch a path-traversal CVE (GHSA-r28c-9q8g-f849) ([#140](https://github.com/SnapDogRocks/snapdog-os/issues/140)) ([b83a732](https://github.com/SnapDogRocks/snapdog-os/commit/b83a732c2d136107faa53f5db319676268dcd60e))

## [0.14.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.13.1...snapdog-ctrl-v0.14.0) (2026-07-22)


### ⚠ BREAKING CHANGES

* In-device updates now accept only signed RAUC bundles; the raw flash API, WebUI, and CLI contract have been removed.

### Features

* remove raw image recovery hatch ([#134](https://github.com/SnapDogRocks/snapdog-os/issues/134)) ([a18f020](https://github.com/SnapDogRocks/snapdog-os/commit/a18f020638006867cd15bc9df66e4c436fa0807a))

## [0.13.1](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.13.0...snapdog-ctrl-v0.13.1) (2026-07-22)


### Bug Fixes

* **ctrl:** make firmware update progress truthful ([#132](https://github.com/SnapDogRocks/snapdog-os/issues/132)) ([3426d24](https://github.com/SnapDogRocks/snapdog-os/commit/3426d24b069ef3e0e8f68b7d4a3a30b16a817122))

## [0.13.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.12.2...snapdog-ctrl-v0.13.0) (2026-07-22)


### Features

* **ctrl:** apply server config transactionally ([#130](https://github.com/SnapDogRocks/snapdog-os/issues/130)) ([061bb28](https://github.com/SnapDogRocks/snapdog-os/commit/061bb28197db18f0aa0bfc5f30e0fbd4bccc65cf))

## [0.12.2](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.12.1...snapdog-ctrl-v0.12.2) (2026-07-22)


### Bug Fixes

* **webui:** resolve production security audit ([#121](https://github.com/SnapDogRocks/snapdog-os/issues/121)) ([acc12c0](https://github.com/SnapDogRocks/snapdog-os/commit/acc12c04e628efd009db80a30f87c32ecd84a3c1))

## [0.12.1](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.12.0...snapdog-ctrl-v0.12.1) (2026-07-18)


### Bug Fixes

* **ctrl:** make automatic updates reliable ([f61e4ad](https://github.com/SnapDogRocks/snapdog-os/commit/f61e4ad795b5de0bf7edfa603dddbc19c86fb70c))
* **ctrl:** make automatic updates reliable ([9ca002b](https://github.com/SnapDogRocks/snapdog-os/commit/9ca002bbc2a6e447051af5f24b590e9a286582b0))

## [0.12.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.11.0...snapdog-ctrl-v0.12.0) (2026-07-17)


### Features

* **ctrl:** server-side login lockout + password UX overhaul ([3e67b17](https://github.com/SnapDogRocks/snapdog-os/commit/3e67b176671e98c55ed7d7051b367f6a5e27a0e7))
* **ctrl:** server-side login lockout + password UX overhaul ([24aa763](https://github.com/SnapDogRocks/snapdog-os/commit/24aa763d3899cf34904c028a32c22514fa532140))


### Bug Fixes

* **webui:** correct i18n key mix-up from merging with the i18n-conversion branch ([46a92ba](https://github.com/SnapDogRocks/snapdog-os/commit/46a92bad659dd8a13bdfe98fc85f9c6e96c53880))

## [0.11.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.10.1...snapdog-ctrl-v0.11.0) (2026-07-17)


### Features

* **webui:** translate remaining hardcoded strings, add Italian locale ([#112](https://github.com/SnapDogRocks/snapdog-os/issues/112)) ([b6a1bf8](https://github.com/SnapDogRocks/snapdog-os/commit/b6a1bf8442211f62a78bc5725197b3f8d2f3ed49))

## [0.10.1](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.10.0...snapdog-ctrl-v0.10.1) (2026-07-15)


### Bug Fixes

* **ctrl:** resume update on reload + reboot-when-staged (no reinstall) ([#102](https://github.com/SnapDogRocks/snapdog-os/issues/102)) ([4c9cf9a](https://github.com/SnapDogRocks/snapdog-os/commit/4c9cf9a64296469d6e3255c9bc3916b0fba9586f))

## [0.10.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.9.2...snapdog-ctrl-v0.10.0) (2026-07-15)


### Features

* **ctrl:** updater view — channel refresh, downgrade & honest reconnect status ([#98](https://github.com/SnapDogRocks/snapdog-os/issues/98)) ([d2057b0](https://github.com/SnapDogRocks/snapdog-os/commit/d2057b033bb75a372e34ace1c96c370bcb5dc541))

## [0.9.2](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.9.1...snapdog-ctrl-v0.9.2) (2026-07-12)


### Bug Fixes

* **webui:** show the reconnect overlay immediately on any reboot ([#91](https://github.com/SnapDogRocks/snapdog-os/issues/91)) ([57eeed9](https://github.com/SnapDogRocks/snapdog-os/commit/57eeed91fdef681b2917ad6bfdac7ee3b8f12fad))

## [0.9.1](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.9.0...snapdog-ctrl-v0.9.1) (2026-07-11)


### Bug Fixes

* **ctrl:** reliable local-time auto-update scheduler + NTP hardening + save UX ([#86](https://github.com/SnapDogRocks/snapdog-os/issues/86)) ([a6f1b18](https://github.com/SnapDogRocks/snapdog-os/commit/a6f1b18ac9aeddc04f960485247e03da84f00dcc))

## [0.9.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.8.1...snapdog-ctrl-v0.9.0) (2026-07-11)


### Features

* **webui:** complete i18n + enforce full translation (build/commit/CI gates) ([#82](https://github.com/SnapDogRocks/snapdog-os/issues/82)) ([86283a8](https://github.com/SnapDogRocks/snapdog-os/commit/86283a870ec5e9609fefb2cdef2bca91fa0c8f02))

## [0.8.1](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.8.0...snapdog-ctrl-v0.8.1) (2026-07-09)


### Bug Fixes

* **ctrl:** use tryboot-aware reboot in the auto-update loop ([#75](https://github.com/SnapDogRocks/snapdog-os/issues/75)) ([e376ec0](https://github.com/SnapDogRocks/snapdog-os/commit/e376ec06aed9c6b6b089f0ec4c3a66d6f2ab4b9e))

## [0.8.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.7.1...snapdog-ctrl-v0.8.0) (2026-07-09)


### Features

* **webui:** confirm Wi-Fi disconnect when it is the device's only link ([#73](https://github.com/SnapDogRocks/snapdog-os/issues/73)) ([d6d9380](https://github.com/SnapDogRocks/snapdog-os/commit/d6d9380b78546cb6c0e128d870e607fa0814107c))


### Bug Fixes

* **webui:** stale WiFi-disconnect state and client-config defaults flash ([#71](https://github.com/SnapDogRocks/snapdog-os/issues/71)) ([fe69844](https://github.com/SnapDogRocks/snapdog-os/commit/fe6984457f39da3ddcab5ccd4c6c9ca3a10d0a34))

## [0.7.1](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.7.0...snapdog-ctrl-v0.7.1) (2026-07-08)


### Bug Fixes

* **snapdog-ctrl:** address PR review comments, split template service into dedicated rw/ro services, and propagate errors ([7d01964](https://github.com/SnapDogRocks/snapdog-os/commit/7d0196478b97041f618cb7710404acb24492b876))
* **snapdog-ctrl:** drop CAP_SYS_ADMIN by using systemd remount helper ([940a4ff](https://github.com/SnapDogRocks/snapdog-os/commit/940a4ffa7654b235bfecd95b5c011726e5690d6b), [fbb4071](https://github.com/SnapDogRocks/snapdog-os/commit/fbb407198c53a8e3d4286e3e04034625d7e3c2d1))

## [0.7.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.6.0...snapdog-ctrl-v0.7.0) (2026-07-08)


### Features

* device-setup, OTA-update & hardware-detection overhaul ([#58](https://github.com/SnapDogRocks/snapdog-os/issues/58)) ([223acd7](https://github.com/SnapDogRocks/snapdog-os/commit/223acd768440e1da6504d7fbc212d91087259e4f))
* **rauc:** add RPi tryboot A/B rollback for OTA ([18592d7](https://github.com/SnapDogRocks/snapdog-os/commit/18592d7776cfeb01bae2b2a50e432cf761a33ad8))
* **rauc:** tryboot A/B rollback and OTA upgrade hardening ([b4122bf](https://github.com/SnapDogRocks/snapdog-os/commit/b4122bff03624e24f5a5379b78a2c78b3e2c4a9e))
* **webui:** gate hardware tuning behind an apply + reboot-choice requester ([5dd370f](https://github.com/SnapDogRocks/snapdog-os/commit/5dd370f4425aca2d21b9b0b9cac5975113a6793c))
* **webui:** hardware tuning — apply + reboot-choice requester ([aa5a0f3](https://github.com/SnapDogRocks/snapdog-os/commit/aa5a0f39703b2a41010b23cc5f6d3fe6c37debaa))


### Bug Fixes

* **buildroot:** resolve various read-only rootfs and server startup quirks ([a61a678](https://github.com/SnapDogRocks/snapdog-os/commit/a61a6788dca48aab52d3ac8dec9478238b64618f))
* **ctrl:** drive update progress from real RAUC status, surface errors ([78d1adb](https://github.com/SnapDogRocks/snapdog-os/commit/78d1adb9cec943d75bfa0c61d1b4c0b5472f1171))
* **ctrl:** read timezone from the localtime symlink chain (not timedatectl) ([#61](https://github.com/SnapDogRocks/snapdog-os/issues/61)) ([b343034](https://github.com/SnapDogRocks/snapdog-os/commit/b3430342db61deda11b0c62b7c372ea309233edc))
* **ctrl:** report real update signature status + in-app install confirm ([33e545b](https://github.com/SnapDogRocks/snapdog-os/commit/33e545b2668e24f4ea2f8b0a3fb0ec7c50c3885d))
* **ctrl:** SSH toggle, WiFi boot, DAC-detect SSOT and soundcard dropdown ([8a621fc](https://github.com/SnapDogRocks/snapdog-os/commit/8a621fcd615100b7d08fe664b08c42ca7956f9d3))
* **ctrl:** stop auto-update reinstall loop with version gate + failed-bundle tracking ([fbd6b87](https://github.com/SnapDogRocks/snapdog-os/commit/fbd6b87b508586dcea5a6b72d956f97b716a12f5))
* **ota:** make snapdog-update OTA work end-to-end (four device-side bugs) ([64a52a5](https://github.com/SnapDogRocks/snapdog-os/commit/64a52a586e48ea5a9c35df880b16539b5f7885b1))
* SSH, WiFi, DAC auto-detect and soundcard picker on the read-only rootfs ([66c7ee8](https://github.com/SnapDogRocks/snapdog-os/commit/66c7ee83797e55dec4da47c2c6332d30e9faa47f))
* **webui:** address PR review on hardware-tuning draft state ([2643b19](https://github.com/SnapDogRocks/snapdog-os/commit/2643b1961e4e8ca6a4be99960d4f109c50da9c4f))

## [0.6.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.5.0...snapdog-ctrl-v0.6.0) (2026-06-21)


### Features

* **network:** in-process captive DNS + DHCP option 114, drop dnsmasq ([1438904](https://github.com/SnapDogRocks/snapdog-os/commit/143890477991a21f50d1f5219953df295e991fde))


### Bug Fixes

* **network:** ConfigureWithoutCarrier on AP so networkd assigns IP before hostapd ([32a9143](https://github.com/SnapDogRocks/snapdog-os/commit/32a91431056e84a08fcc17f0fe6b0b70cb1a2f6b))
* **server_config:** drop redundant deref in KNX test asserts ([f94b486](https://github.com/SnapDogRocks/snapdog-os/commit/f94b486055cd8448af21d07ca406afb8e7d588db))
* **webui:** bump hono to 4.12.26 and js-yaml to 4.2.0 ([0fbc71e](https://github.com/SnapDogRocks/snapdog-os/commit/0fbc71ee133488661f8a0eb1216e508980481f0f))

## [0.5.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.4.0...snapdog-ctrl-v0.5.0) (2026-06-14)


### Features

* **ctrl:** expand KNX zone group addresses in config generator ([65b23a3](https://github.com/SnapDogRocks/snapdog-os/commit/65b23a3a81cece4743e0408d14879be5989bf985))
* **webui:** expand settings UI with KNX addresses and styling improvements ([ac25040](https://github.com/SnapDogRocks/snapdog-os/commit/ac25040442edfa96652c53ddf313779d8d3a82cb))

## [0.4.0](https://github.com/SnapDogRocks/snapdog-os/compare/snapdog-ctrl-v0.3.0...snapdog-ctrl-v0.4.0) (2026-06-07)


### Features

* **audio:** auto-detect DAC at startup + immediate reboot ([420121f](https://github.com/SnapDogRocks/snapdog-os/commit/420121f4aa24638ccff8d13865e8ba4052865411))
* **audio:** auto-detect DAC from HAT EEPROM ([4afa543](https://github.com/SnapDogRocks/snapdog-os/commit/4afa54353de4b27809f5ed99ca342860202bc001))
* **audio:** auto-detect DAC UX improvements ([24f63af](https://github.com/SnapDogRocks/snapdog-os/commit/24f63af7b6d4ec298a06b795488c1c564d400ec0))
* **audio:** default codec f32lz4 + 32-bit depth ([c731e3d](https://github.com/SnapDogRocks/snapdog-os/commit/c731e3d8959faf7b19f516d466cf72e306f4e8da))
* **auth:** optional password protection for web UI ([4fc0f6d](https://github.com/SnapDogRocks/snapdog-os/commit/4fc0f6dcc41bbbfefab0d0f630f5687daafb0e5d))
* **auth:** unified device password (WebUI + console) ([f541db4](https://github.com/SnapDogRocks/snapdog-os/commit/f541db49b21ac652a266e34c6673758fe996aeab))
* **ctrl:** derive version from git describe ([9147656](https://github.com/SnapDogRocks/snapdog-os/commit/9147656d976dc0eb9b5ce718e7ed8c2ec302c17a))
* **ctrl:** Now Playing mini-player with MPRIS2 D-Bus integration ([c2757f5](https://github.com/SnapDogRocks/snapdog-os/commit/c2757f5f3bd73b7d77f68572576fb4815cae7777))
* **ctrl:** show real IP address in startup log ([64ed85e](https://github.com/SnapDogRocks/snapdog-os/commit/64ed85e112036abb96fa7f0c960ca53d93571752))
* **mdns:** feature-gated mDNS backends (astro-dnssd default, mdns-sd alt) ([a0662c4](https://github.com/SnapDogRocks/snapdog-os/commit/a0662c4b9a41e4f5ebe19d08386c6a50e1bca141))
* preflight health check + warning banner in WebUI ([c6ac7df](https://github.com/SnapDogRocks/snapdog-os/commit/c6ac7df81d1799000cfe5d6d0cb8f5f3d63f045d))
* **rauc:** enterprise-grade OTA via RAUC ([ff030f1](https://github.com/SnapDogRocks/snapdog-os/commit/ff030f1c7a174ab7b44955985070a46fc5b304e1))
* **rauc:** Phase 3 — snapdog-ctrl D-Bus integration ([36143f5](https://github.com/SnapDogRocks/snapdog-os/commit/36143f5c05d4229112858544aa104d3058af5d9e))
* reboot confirmation after manual update + raw flash escape hatch ([8d33f0f](https://github.com/SnapDogRocks/snapdog-os/commit/8d33f0f76ffbcb4ac482c3e87fd89a77b5269cc2))
* **server:** add name, advertise_snapcast, airplay.mode, subsonic.format, client.icon, client.max_volume ([f020f7c](https://github.com/SnapDogRocks/snapdog-os/commit/f020f7c2005bd87037e28399a993f5ff796ca7e7))
* **server:** API keys management in WebUI ([1e57ad9](https://github.com/SnapDogRocks/snapdog-os/commit/1e57ad939f8359c5147b6500d841ed914262445a))
* **server:** backend — toml_edit config module + buildroot package + API ([108be99](https://github.com/SnapDogRocks/snapdog-os/commit/108be99e17987e01b4f54d94f616a97754720e55))
* **settings:** export/import device settings as tar.gz ([f031922](https://github.com/SnapDogRocks/snapdog-os/commit/f03192269e910e23167592f6a1b2e9cada1ba46a))
* show component versions in Dashboard ([f700a42](https://github.com/SnapDogRocks/snapdog-os/commit/f700a42ffcf36d0c286c4f95fd21d4e8faa47e60))
* snapdog-ctrl manages all optional services ([a22fd91](https://github.com/SnapDogRocks/snapdog-os/commit/a22fd918a1d195cb20e2c36db6f5d49d61cf8904))
* **snapdog-ctrl:** Rust device config service ([a033567](https://github.com/SnapDogRocks/snapdog-os/commit/a033567ed8cd23756bdfacc7058b7c6db3df7faa))
* **softap:** configurable enable + password via ctrl.toml ([857b4c7](https://github.com/SnapDogRocks/snapdog-os/commit/857b4c7482f93186952de61f502fa7212f1789b6))
* **softap:** derive unique SSID from WiFi MAC address ([f4163e1](https://github.com/SnapDogRocks/snapdog-os/commit/f4163e190e83df7fdb40bc34e00d3b8b7b8384ec))
* **tuning:** add accessible hover-and-tap tooltips for tuning options ([d800c2a](https://github.com/SnapDogRocks/snapdog-os/commit/d800c2aa00682da1b98740bbbe4728c3d2abb5f4))
* **tuning:** implement device-agnostic hardware tuning HAL ([a5dc600](https://github.com/SnapDogRocks/snapdog-os/commit/a5dc6009913843a8947514cf3a4c8e3fa541c621))
* **tuning:** write full RT scheduling overrides in systemd drop-in ([9e4333f](https://github.com/SnapDogRocks/snapdog-os/commit/9e4333ff5099d6ca3c692b49a5dae53c69135db1))
* **ui:** device name, emoji picker, volume slider, airplay mode, subsonic format ([6dc0848](https://github.com/SnapDogRocks/snapdog-os/commit/6dc0848ce223a7e273dc745b82df3dff42c9a811))
* **update:** add interval setting (daily/weekly/monthly) ([2e07fb7](https://github.com/SnapDogRocks/snapdog-os/commit/2e07fb719df085729a52aba3ad2e4e690c3f1d8f))
* **update:** auto-update scheduler ([28780b5](https://github.com/SnapDogRocks/snapdog-os/commit/28780b5727d03a2a54e967042a75ec65e9c434cd))
* **webui:** Next.js 16 static UI with 7 tabs ([77ed96e](https://github.com/SnapDogRocks/snapdog-os/commit/77ed96eeccde36c32146687b6ea678447e2bb231))
* **webui:** Server tab with sub-tabs + Client enable/disable ([0b1b53b](https://github.com/SnapDogRocks/snapdog-os/commit/0b1b53b55d23b68dba2e4f35f0e763f70782ee82))
* **webui:** upgrade Next.js 15→16 (Turbopack) ([00a1a95](https://github.com/SnapDogRocks/snapdog-os/commit/00a1a9558fbde9f07a4eef4dfe0828d89535ed32))


### Bug Fixes

* address code review findings ([0be27bd](https://github.com/SnapDogRocks/snapdog-os/commit/0be27bdc313bae6867b58e08e04a9ae7e8c0887d))
* address remaining code review findings ([fe05f98](https://github.com/SnapDogRocks/snapdog-os/commit/fe05f98a7749e17baea5804162c38b4cb1f28346))
* **ci:** add x86_64 native optional deps for Next.js Turbopack ([632e219](https://github.com/SnapDogRocks/snapdog-os/commit/632e219b53656811b63eb83a9a874ceaf681ee00))
* **ci:** downgrade Next.js 16→15 (removes Turbopack native dep requirement) ([51c3cd6](https://github.com/SnapDogRocks/snapdog-os/commit/51c3cd6ce2439593a569145d2b436aea4bae7d8e))
* **ci:** update sanity checks for RAUC + auto-reboot after update ([ed553a7](https://github.com/SnapDogRocks/snapdog-os/commit/ed553a7d77c569b0070d5a75cf1acbc6b1aa63e8))
* **ci:** use npm install instead of npm ci (resolves platform-specific native deps) ([393161a](https://github.com/SnapDogRocks/snapdog-os/commit/393161a8228156183e1a26acece038acd5d65f71))
* **config:** set subsonic cache to tmpfs, remove managed=true ([20665e6](https://github.com/SnapDogRocks/snapdog-os/commit/20665e673a95589343a6c1d0cd84af3ae685aa77))
* correct update URL (updates.snapdog.cc, not update.snapdog.cc) ([dc49338](https://github.com/SnapDogRocks/snapdog-os/commit/dc49338c224089ce9d0388018380db6a0774cf93))
* derive inactive partition from cmdline (supports NVMe + eMMC) ([6122eec](https://github.com/SnapDogRocks/snapdog-os/commit/6122eec7bde5dc4524226091a0449a929d2cc4ff))
* **dev:** add @parcel/watcher dependency (fixes pre-push hook on macOS) ([f9dd825](https://github.com/SnapDogRocks/snapdog-os/commit/f9dd825fbc6753de15a1665bbe24c5083f33fd93))
* don't invite users to manually edit managed config file ([b0d22bc](https://github.com/SnapDogRocks/snapdog-os/commit/b0d22bc37811c51f155d2b2c430036345c4d9ade))
* downgrade eslint to v9 (v10 incompatible with eslint-config-next) ([3d794f2](https://github.com/SnapDogRocks/snapdog-os/commit/3d794f2ba09bbfd2b56935cf7a1ea73e4a9c5e4f))
* extract magic time constants in auto_update ([2b753ec](https://github.com/SnapDogRocks/snapdog-os/commit/2b753ecc763a28c2481cd624ba5545d2d75e798d))
* harden system operations and partition handling ([bd5441e](https://github.com/SnapDogRocks/snapdog-os/commit/bd5441e7d5fbdd7d4b6ba1fc38cf29133fa65c80))
* **mock:** complete mock coverage for all API endpoints ([f24b1bf](https://github.com/SnapDogRocks/snapdog-os/commit/f24b1bfb034bc339b75560ed864443dda8eb8783))
* **network:** kernel panic in brcmfmac P2P during AP start ([953dbc8](https://github.com/SnapDogRocks/snapdog-os/commit/953dbc8a925b4caee6c198dfdc4e9da686616fb6))
* **network:** only start AP if no network at all, auto-close on connect ([f15c7ca](https://github.com/SnapDogRocks/snapdog-os/commit/f15c7cae65bcbbb9828c2db92f6d4e19008fdb4a))
* **network:** stop resolved before starting dnsmasq in AP mode ([3c06e08](https://github.com/SnapDogRocks/snapdog-os/commit/3c06e08efb9e6531d5250642c3e9090974e519b9))
* **network:** validate setup SSID derivation ([25141aa](https://github.com/SnapDogRocks/snapdog-os/commit/25141aa8256230d36db837a4701b46a10fc367a4))
* never panic on critical health issues, show error screen instead ([3df22c7](https://github.com/SnapDogRocks/snapdog-os/commit/3df22c710cce5cb2908bb141b2fb1ebd0dde8d12))
* regenerate lockfile with Node 22.13.0 (matches CI) ([3ec4807](https://github.com/SnapDogRocks/snapdog-os/commit/3ec48075c9f37e739bc7b0857a895b7baa1eecdc))
* regenerate package-lock.json (sync with package.json) ([ae80c73](https://github.com/SnapDogRocks/snapdog-os/commit/ae80c73908afdd3eefbc277e0103d43dbbc6ed8f))
* remove core dump from repo, add to gitignore ([70ced5e](https://github.com/SnapDogRocks/snapdog-os/commit/70ced5e627cfa8c30efe87c5e9501d9b0e836063))
* remove core dump, add to gitignore ([5804820](https://github.com/SnapDogRocks/snapdog-os/commit/5804820e8d4fc9931eadecb08a625dd3fd520a45))
* replace all metaneutrons references with SnapDogRocks org ([431bf49](https://github.com/SnapDogRocks/snapdog-os/commit/431bf49df7aa5435fd5286572501536f556bfc2b))
* resolve all lint issues + upgrade deps ([67a2fca](https://github.com/SnapDogRocks/snapdog-os/commit/67a2fca65ada68e8f664f3e1024efce1939a98e3))
* resolve all TODOs, dead code, and unjustified allows ([e2ca66a](https://github.com/SnapDogRocks/snapdog-os/commit/e2ca66a65d819640003e78a684f5dd0bcb230ab8))
* resolve clippy warnings for closures and map_or in config_txt.rs ([7a10f25](https://github.com/SnapDogRocks/snapdog-os/commit/7a10f2533fb720690ba8f6d6f41ff4498c7b622f))
* resolve mpris_client compilation and clippy errors in release builds ([aa5a5d2](https://github.com/SnapDogRocks/snapdog-os/commit/aa5a5d2884a33012830828275ec37969509385ae))
* **softap:** restart resolved + bind dnsmasq to wlan0 only ([f1129d7](https://github.com/SnapDogRocks/snapdog-os/commit/f1129d7391c2a62c0b7a51dba3af0df94b95217d))
* suppress dead_code warnings for unused RAUC helpers ([bce8fa7](https://github.com/SnapDogRocks/snapdog-os/commit/bce8fa79c54809e61dd2a41e63628fa155f5189d))
* suppress unused variable warning in trigger_update ([828488d](https://github.com/SnapDogRocks/snapdog-os/commit/828488d9430d7efae42b409cb183a8e9d2d0eda1))
* **tuning:** make config.txt parsing robust to spacing, inline comments, and arguments ([703ccf0](https://github.com/SnapDogRocks/snapdog-os/commit/703ccf0869945ed4705d3c17ad5ceb1909373ebb))
* **tuning:** resolve clippy compiler and lint warnings ([b95844f](https://github.com/SnapDogRocks/snapdog-os/commit/b95844f9f1b7f9175e369ebcdbeafe0afa0a70b5))
* **ui:** About modal 50px narrower (398px) ([3ed6a1d](https://github.com/SnapDogRocks/snapdog-os/commit/3ed6a1d00023bf2d4620c46c102ac85bae8b7ce9))
* **ui:** About modal grid 2/3 + 1/3 (model/source wider, version/license narrower) ([a59c153](https://github.com/SnapDogRocks/snapdog-os/commit/a59c1534758dcc2f67fdd6f27cffe4c2a22cff10))
* **ui:** add placeholder hint to AirPlay password field (i18n) ([b2f484b](https://github.com/SnapDogRocks/snapdog-os/commit/b2f484b0a33257b5b5b03dc0289197283016338e))
* **ui:** codec-aware bit depth constraints ([a09800a](https://github.com/SnapDogRocks/snapdog-os/commit/a09800a1a7eabfad3addf80fa31dadbfbdb02c76))
* **ui:** remove translate-x overflow on About modal cards ([b662ff8](https://github.com/SnapDogRocks/snapdog-os/commit/b662ff8010db5217140d381ea4f5a7f6c87bb7ea))
* **ui:** update AutoUpdateSettings to match RAUC API (channel instead of interval) ([f8aa6d5](https://github.com/SnapDogRocks/snapdog-os/commit/f8aa6d51fe2167a0fa4a7adcaf8304c3f3dda1a5))
* **ui:** widen About modal (max-w-sm → max-w-md) ([c4447d6](https://github.com/SnapDogRocks/snapdog-os/commit/c4447d6e95411bbb883977dcb767a9fb72e3e7ea))
* **update:** extend raw flash challenge ttl ([0ecd2e5](https://github.com/SnapDogRocks/snapdog-os/commit/0ecd2e554b49ae52f1b391d974fbe26fef7eb91e))
* **webui:** replace all direct fetch() with api client ([62351d3](https://github.com/SnapDogRocks/snapdog-os/commit/62351d361a91b7addf04d3972d7961183ac02f61))
* **webui:** resolve ESLint cascading setState error in auth effect ([caa1832](https://github.com/SnapDogRocks/snapdog-os/commit/caa18322731adfd3e11c002f58de18b58d0a1351))
* write OS version to /etc/snapdog-os.version during build ([bca0208](https://github.com/SnapDogRocks/snapdog-os/commit/bca0208087e2495d72cd05f358e4def07a783295))
* **ws:** exempt /api/ws from authentication and resolve all-features mDNS type mismatch ([d27f24e](https://github.com/SnapDogRocks/snapdog-os/commit/d27f24e3ebc8d19696c7222b592d05b4bdef7d8c))
