//! The published dumps of the BBC Micro firmware, by chip, size and SHA-1.
//!
//! The names and checksums are those of MAME's ROM sets `bbcb`, `bbcbp` and `bbcm`, and of its SAA5050. `emu198x-shell` finds
//! a chip by them whatever its file is called, on its own or in a set's zip.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::{
    BASIC_FIRMWARE_ID, BPLUS_MOS_FIRMWARE_ID, FONT_FIRMWARE_ID, MASTER_MOS_FIRMWARE_ID,
    MASTER_ROMS, MOS_FIRMWARE_ID, Model,
};

const OS12: DumpPart = DumpPart::whole(
    "os12.rom",
    0x4000,
    "0d9bcaf6a393c9ce2359ed700ddb53c232c2c45d",
);
const OS10: DumpPart = DumpPart::whole(
    "os10.rom",
    0x4000,
    "d35f6723132aabe3c4d00fc16fd9ecc6768df753",
);
const OS092: DumpPart = DumpPart::whole(
    "os092.rom",
    0x4000,
    "dca33995c0d008a527efe923d03333394b01022c",
);
const BASIC2: DumpPart = DumpPart::whole(
    "basic2.rom",
    0x4000,
    "4a7393f3a45ea309f744441c16723e2ef447a281",
);
const BASIC1: DumpPart = DumpPart::whole(
    "basic1.rom",
    0x4000,
    "890f6e3e7fab3340f75b85e93ff29332bc9ecb2e",
);
const SAA5050: DumpPart =
    DumpPart::whole("saa5050", 0x3C0, "6c8daba70374e5aa3a6402f24cdc5f8677d58a0f");
/// IC71 of the B+: BASIC 2, then OS 2.00.
const BPOS2: DumpPart = DumpPart::whole(
    "bpos2.ic71",
    0x8000,
    "ea7d3a7e3ee1ecfaa1483af994048057362b01f2",
);
/// IC24 of the Master 128: the MOS, then sideways banks 9 to 15.
const MOS320: DumpPart = DumpPart::whole(
    "mos320.ic24",
    0x20000,
    "eacacbec3892dc4809ad5800e6c8299ff9eb528f",
);
/// Acorn's 1989 upgrade, laid out as [`MOS320`] is.
const MOS350: DumpPart = DumpPart::whole(
    "mos350.ic24",
    0x20000,
    "85211b5bc7c7a269952d2b063b7ec0e1f0196803",
);

const MODEL_B: &[KnownFirmware] = &[
    KnownFirmware::new(MOS_FIRMWARE_ID, &[OS12]),
    KnownFirmware::new(MOS_FIRMWARE_ID, &[OS10]),
    KnownFirmware::new(MOS_FIRMWARE_ID, &[OS092]),
    KnownFirmware::new(BASIC_FIRMWARE_ID, &[BASIC2]),
    KnownFirmware::new(BASIC_FIRMWARE_ID, &[BASIC1]),
    KnownFirmware::new(FONT_FIRMWARE_ID, &[SAA5050]),
];

const B_PLUS: &[KnownFirmware] = &[
    KnownFirmware::new(BPLUS_MOS_FIRMWARE_ID, &[BPOS2.slice(0x4000, 0x4000)]),
    KnownFirmware::new(BASIC_FIRMWARE_ID, &[BPOS2.slice(0, 0x4000)]),
    KnownFirmware::new(BASIC_FIRMWARE_ID, &[BASIC2]),
    KnownFirmware::new(FONT_FIRMWARE_ID, &[SAA5050]),
];

const MASTER_128: &[KnownFirmware] = &[
    KnownFirmware::new(MASTER_MOS_FIRMWARE_ID, &[MOS320.slice(0, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[0].id, &[MOS320.slice(0x04000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[1].id, &[MOS320.slice(0x08000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[2].id, &[MOS320.slice(0x0C000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[3].id, &[MOS320.slice(0x10000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[4].id, &[MOS320.slice(0x14000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[5].id, &[MOS320.slice(0x18000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[6].id, &[MOS320.slice(0x1C000, 0x4000)]),
    KnownFirmware::new(MASTER_MOS_FIRMWARE_ID, &[MOS350.slice(0, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[0].id, &[MOS350.slice(0x04000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[1].id, &[MOS350.slice(0x08000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[2].id, &[MOS350.slice(0x0C000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[3].id, &[MOS350.slice(0x10000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[4].id, &[MOS350.slice(0x14000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[5].id, &[MOS350.slice(0x18000, 0x4000)]),
    KnownFirmware::new(MASTER_ROMS[6].id, &[MOS350.slice(0x1C000, 0x4000)]),
    KnownFirmware::new(FONT_FIRMWARE_ID, &[SAA5050]),
];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::BbcModelB => MODEL_B,
        Model::BbcBPlus => B_PLUS,
        Model::Master128 => MASTER_128,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        for model in Model::ALL {
            let sources = model.firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(
                    entry.image_size(),
                    if entry.id == FONT_FIRMWARE_ID {
                        960
                    } else {
                        0x4000
                    },
                    "{model:?}: {}",
                    entry.id
                );
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}
