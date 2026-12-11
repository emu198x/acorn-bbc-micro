#!/usr/bin/env python3
"""Build synthetic, fully-free firmware images that prove a machine boots.

Most machines here need their manufacturer's ROM to reach a prompt, and that
ROM cannot be copied to a public CI runner. So the claim that matters most —
"does this machine start at all" — is the one public CI can least often
check.

A synthetic firmware image answers a weaker but real version of it. Every
machine crate takes its ROM as bytes, so the ROM socket can hold code this
project wrote. That proves the reset vector is fetched, the ROM is readable
where the memory map says it is, the CPU executes, the video chip takes its
programming, and a frame reaches the framebuffer.

**It does not prove the manufacturer's firmware boots.** That is a different
and stronger claim, available only where the real ROM may be distributed —
the Sinclair and Amstrad line, which boots its own firmware in CI. The two
should be worded differently wherever they are reported.

## The BBC Micro images

A firmware image that programs the 6845 and the Video ULA, and a control
image that spins immediately without touching any hardware.

`--check` rebuilds the images and compares them with the committed files
instead of writing, for CI.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

HERE = Path(__file__).parent

def _6502_rom(program: bytes, size: int, base: int) -> bytes:
    """A 6502 ROM with its reset vector pointed at the first byte."""
    rom = bytearray(b"\xFF" * size)
    rom[:len(program)] = program
    vector = size - 4
    rom[vector] = base & 0xFF
    rom[vector + 1] = base >> 8
    return bytes(rom)

BBC_CRTC = [
    (0, 127), (1, 80), (2, 98), (3, 0x28), (4, 38), (5, 0), (6, 32),
    (7, 34), (8, 0), (9, 7), (10, 0x20), (11, 8), (12, 0x06), (13, 0x00),
]


def acorn_bbc_micro() -> bytes:
    """BBC Micro, 16 KiB MOS ROM at `$C000`.

    The 6845 is at `$FE00`/`$FE01`, the Video ULA's control register at
    `$FE20` and its palette at `$FE21`.

    The screen is never filled. Every one of the sixteen logical colours is
    mapped to the same physical colour instead, so whatever uninitialised
    screen RAM holds, the display shows one colour. A palette write is
    `(logical << 4) | (physical EOR 7)`.
    """
    physical = 1
    code = bytearray([0x78])                                 # sei
    for reg, val in BBC_CRTC:
        code += bytes([0xA2, reg, 0x8E, 0x00, 0xFE])         # ldx #reg ; stx $FE00
        code += bytes([0xA9, val, 0x8D, 0x01, 0xFE])         # lda #val ; sta $FE01
    code += bytes([0xA9, 0x9C, 0x8D, 0x20, 0xFE])            # lda #$9C ; sta $FE20
    code += bytes([0xA9, (physical ^ 7) & 0x0F])             # lda #(P EOR 7)
    code += bytes([0xA2, 0x10])                              # ldx #16
    loop = len(code)
    code += bytes([0x8D, 0x21, 0xFE])                        # sta $FE21
    code += bytes([0x18, 0x69, 0x10])                        # clc ; adc #$10
    code += bytes([0xCA])                                    # dex
    code += bytes([0xD0, (loop - (len(code) + 2)) & 0xFF])   # bne loop
    here = len(code)
    code += bytes([0x4C, (0xC000 + here) & 0xFF, (0xC000 + here) >> 8])
    return _6502_rom(bytes(code), 0x4000, 0xC000)


def acorn_bbc_micro_control() -> bytes:
    return _6502_rom(bytes([0x78, 0x4C, 0x01, 0xC0]), 0x4000, 0xC000)


# name -> builder.
IMAGES = {
    "acorn-bbc-micro.rom": acorn_bbc_micro,
    "acorn-bbc-micro-control.rom": acorn_bbc_micro_control,
}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out-dir", type=Path, default=HERE)
    parser.add_argument(
        "--check",
        action="store_true",
        help="rebuild and compare with the committed images instead of writing",
    )
    args = parser.parse_args()

    drifted = []
    for name, builder in sorted(IMAGES.items()):
        path = args.out_dir / name
        image = builder()
        if args.check:
            current = path.read_bytes() if path.exists() else b""
            if current != image:
                drifted.append(name)
        else:
            path.write_bytes(image)
            print(f"wrote {path} ({len(image)} bytes)")

    if drifted:
        print(f"synthetic firmware images have drifted: {', '.join(drifted)}", file=sys.stderr)
        print(
            "Run `python3 test-data/synthetic-firmware/build-synthetic-firmware.py` and commit.",
            file=sys.stderr,
        )
        return 1
    if args.check:
        print(f"synthetic firmware images are current ({len(IMAGES)})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
