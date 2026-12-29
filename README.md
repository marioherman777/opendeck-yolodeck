# OpenDeck YoloLiv YoloDeck plugin

Use the YoloLiv YoloDeck (USB `5500:1001`, 15 LCD keys) with [OpenDeck](https://github.com/nekename/OpenDeck).

Unofficial, not affiliated with YoloLiv. Built together with AI (Anthropic Claude): the idea, the testing on real hardware and the troubleshooting are human, much of the code is AI-written.

## Status

- Linux (Nobara 44, OpenDeck 2.14.4): key images and key presses tested on a real YoloDeck
- Windows, macOS: **not tested**

The plugin only changes what is shown on the keys (images, brightness, sleep). It does not flash firmware or change the boot logo.

## Installation

1. Download `opendeck-yolodeck.plugin.zip` from Releases
2. OpenDeck: Plugins -> Install from file
3. Linux only: get [40-opendeck-yolodeck.rules](40-opendeck-yolodeck.rules) from this repository and run `sudo cp 40-opendeck-yolodeck.rules /etc/udev/rules.d/ && sudo udevadm control --reload-rules && sudo udevadm trigger`
4. Replug the device and restart OpenDeck

If you also have the Ajazz AKP153 plugin with a local YoloDeck patch, remove it first.

## Build

```sh
cargo build --release
mkdir -p dist && cp target/release/opendeck-yolodeck dist/opendeck-yolodeck-linux
./package.sh
```

## Credits

Based on [opendeck-akp153](https://github.com/4ndv/opendeck-akp153) by Andrey Viktorov and the [mirajazz](https://github.com/4ndv/mirajazz) library. This plugin is GPL-3.0; mirajazz is licensed separately (MPL-2.0).
