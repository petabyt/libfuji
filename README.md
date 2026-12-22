# libfuji

A library that can connect connect to Fujifilm digital cameras over WiFi, Bluetooth, and USB.
Reverse-engineered through [black-box testing](https://github.com/petabyt/vcam) of Fuji's apps and software.

This project was started from scratch in 2023 for the [Fudge project](https://github.com/petabyt/fudge) and is independently available after a 2025 refactor.

Implements support for:
- Wireless communication mode (Xapp/Camera Connect)
  - Download photos & video
- Legacy and secure Bluetooth LE pairing modes
  - Shutter control
  - WiFi handover
  - Download status and backup
  - Derivative work (fork) of [Furble](https://github.com/gkoh/furble)
- PC Autosave mode
  - Gallery-like query and download
- Wireless tether shoot/USB tether shoot (X Acquire)
  - Enqueues photo capture downloads
- Raw conversion mode (Raw Studio)
  - D185/FP parser and converter
  - Change most processing settings
  - Output result as JPEG or TIFF

## Credits
- [furble](https://github.com/gkoh/furble) - MIT license
