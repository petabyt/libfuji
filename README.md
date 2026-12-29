# libfuji

A library that can connect connect to Fujifilm digital cameras over WiFi, Bluetooth, and USB. Implements nearly all of Fujifilm's proprietary protocols.

This project was started from scratch in 2023 for the [Fudge project](https://github.com/petabyt/fudge) and has always been developed through 
non-invasive [black-box reverse-engineering](https://github.com/petabyt/vcam) Fujifilm's apps and software.

Implements support for:
- Wireless communication mode (Xapp/Camera Connect)
  - Download photos & video
  - Remote mode (~2015+) and legacy photo viewer mode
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
  - D185/FP1/FP2/FP3 parser and converter
  - Change most processing settings
  - Output result as JPEG or TIFF

## Credits
- [furble](https://github.com/gkoh/furble) - MIT license
