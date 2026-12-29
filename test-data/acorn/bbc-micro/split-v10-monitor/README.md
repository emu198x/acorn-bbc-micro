# BBC version 10 states, continued with the monitor model

Captured on 2 November 2026 by
`emu198x-runtime-acorn-bbc-micro/tests/board_split_compatibility.rs`
(`EMU198X_BBC_CAPTURE=<new directory>`), by restoring the frozen version 10
states in `../split-v10` and running three native frames. These files contain
no Acorn ROM.

A frame now ends where the monitor retraces, at a vertical sync it accepts or
by itself when there is none in range (emu198x/emu198x#2229), rather than when
the CRTC's counter wraps. So the observations frozen beside the states no
longer describe the machine; these replace them, and the states themselves are
unchanged. A version 10 save carries no monitor scan, so its monitor re-locks
at the next vertical sync. `after.state` is the continued state as a version
11 save, which carries the scan. The capture mode refuses to overwrite files.

The `after.state` files were captured again on 29 December 2026, with the
machine's code unchanged. `emu198x-ti-sn76489` 0.1.2 stopped keeping each
channel's samples when nobody takes them, so the sound chip's part of each
state is 44,080 bytes shorter. Every other byte is the same, and so are the
audio, pixels and times.

- `acorn-bbc-master-128.after.state`: SHA-256 `cfd1e8d39020ba96f3c0fdf2f896b29bdf1df4c7eeb80997fa6d42446838ec41`
- `acorn-bbc-master-128.audio`: SHA-256 `54adbf10372b459cdd76772c3f4a19cb52a4deb9f487627392a3c36bfb402c0f`
- `acorn-bbc-master-128.pixels`: SHA-256 `040df1f76ba526cedf5e6d8f489e22f215abd4da494b5a4dfbf38619eff34c30`
- `acorn-bbc-master-128.times.json`: SHA-256 `53527b5b8f095cc216c75eb7bf1053224493775f7f3c949ac6784525cfe03fdf`
- `acorn-bbc-micro-b-plus.after.state`: SHA-256 `f82bbe42af29f6a5351043c6d63037f4622f3aa6b6e255c09bfbd58e4a099199`
- `acorn-bbc-micro-b-plus.audio`: SHA-256 `54adbf10372b459cdd76772c3f4a19cb52a4deb9f487627392a3c36bfb402c0f`
- `acorn-bbc-micro-b-plus.pixels`: SHA-256 `040df1f76ba526cedf5e6d8f489e22f215abd4da494b5a4dfbf38619eff34c30`
- `acorn-bbc-micro-b-plus.times.json`: SHA-256 `53527b5b8f095cc216c75eb7bf1053224493775f7f3c949ac6784525cfe03fdf`
- `acorn-bbc-micro-b.after.state`: SHA-256 `877cdc79d768be5b64b03d2b5af4a7ea996938ff000c8994155cf8ddb6e772e8`
- `acorn-bbc-micro-b.audio`: SHA-256 `54adbf10372b459cdd76772c3f4a19cb52a4deb9f487627392a3c36bfb402c0f`
- `acorn-bbc-micro-b.pixels`: SHA-256 `2258062d0cda7e2b11809e7dd8061129a8c0de32a4c68ffbb0cdcdbc87cb43bd`
- `acorn-bbc-micro-b.times.json`: SHA-256 `ab71af25c0f73e491c4863987ec2fc22c5bd6b9e1a0523a5e64848a76ee45570`
