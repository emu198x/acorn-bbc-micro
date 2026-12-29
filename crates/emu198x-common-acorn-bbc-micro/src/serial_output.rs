//! MC6850 transmit data register and serial ULA cassette output.

use serde::{Deserialize, Serialize};

/// 16 MHz oscillator ticks per serial-ULA transmit clock, after the
/// serial processor's divide-by-13 stage and its rate selector
/// (BBC Service Manual §3.5 and Advanced User Guide §20.9).
const CLOCK_DIVIDERS: [u32; 8] = [13, 26, 52, 104, 208, 832, 1664, 3328];
const MAX_RECORDING_BITS: usize = 8 * 1024 * 1024;

/// A byte on its way from the data register to the line.
///
/// The transmitter works to its own bit clock. It notices a waiting byte at a
/// bit edge, takes it half a bit later, which is when the data register reads
/// as empty, and starts sending it at the next edge. So a byte written to an
/// idle transmitter is taken 0.5 to 1.5 bits later and starts half a bit after
/// that, as timed on a Model B over 3,000 writes at 1200 baud: 420 to 1,260
/// microseconds (stardot.org.uk topic 25152, July 2022). MOS 1.20 depends on
/// the half bit: its interrupt handler sends the same byte again if the
/// register empties before the next byte of a tape block is ready.
///
/// Only idle writes were timed. A byte that follows another is taken the same
/// half bit before it starts, which is half way through the last stop bit.
#[derive(Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Handover {
    #[default]
    Idle,
    Noticed,
    Taken(u8),
}

/// Transmit registers, clock phase and tape output saved with the BBC runtime.
#[derive(Default, Serialize, Deserialize)]
pub struct SerialOutput {
    holding: Option<u8>,
    frame: u16,
    remaining: u8,
    phase: u32,
    leader: usize,
    active: Option<Vec<bool>>,
    rejected: bool,
    completed: Option<Vec<bool>>,
    // Last, so that a snapshot from before it decodes with a zero added.
    handover: Handover,
}

impl SerialOutput {
    pub(super) fn ready(&self) -> bool {
        self.holding.is_none()
    }

    pub(super) fn reset_transmitter(&mut self) {
        // The MOS resets the ACIA after queuing its trailing padding bytes.
        // A partial UART frame has no byte to represent in a standard UEF.
        if let Some(bits) = &mut self.active
            && !self.rejected
            && self.remaining != 0
        {
            if self.remaining == 1 {
                // Only the stop bit is left, and a reset line idles at its level.
                bits.push(true);
            } else {
                let transmitted = 10_u8.saturating_sub(self.remaining);
                bits.truncate(bits.len().saturating_sub(usize::from(transmitted)));
            }
        }
        self.holding = None;
        self.handover = Handover::Idle;
        self.remaining = 0;
        self.phase = 0;
    }

    pub(super) fn write(&mut self, byte: u8) {
        self.holding = Some(byte);
    }

    pub(super) fn tick(&mut self, control: u8, ula: u8, deck_running: bool) {
        let cassette = ula & 0xc0 == 0x80 && deck_running;
        if !cassette {
            if let Some(bits) = self.active.take()
                && !self.rejected
                && self.remaining == 0
                && self.holding.is_none()
                && self.handover == Handover::Idle
            {
                self.completed = Some(bits);
            }
            self.leader = 0;
            self.rejected = false;
        }

        let Some(period) = bit_period(control, ula, cassette) else {
            return;
        };
        // A BBC master tick is eight ticks of the serial ULA's 16 MHz clock.
        let before = self.phase % period;
        self.phase = before + 8;
        if self.handover == Handover::Noticed
            && before < period / 2
            && self.phase >= period / 2
            && let Some(byte) = self.holding.take()
        {
            self.handover = Handover::Taken(byte);
        }
        if self.phase < period {
            return;
        }
        self.phase -= period;

        let bit = self.remaining == 0 || self.frame & 1 != 0;
        if self.remaining != 0 {
            self.frame >>= 1;
            self.remaining -= 1;
        }
        if cassette && !self.rejected {
            if let Some(bits) = &mut self.active {
                if bits.len() >= MAX_RECORDING_BITS {
                    self.rejected = true;
                } else {
                    bits.push(bit);
                }
            } else if matches!(self.handover, Handover::Taken(_)) {
                // The idle mark ends at the same edge that starts the first frame.
                self.active = Some(vec![true; self.leader.min(MAX_RECORDING_BITS - 1) + 1]);
            } else {
                self.leader = (self.leader + 1).min(MAX_RECORDING_BITS - 1);
            }
        }

        if self.remaining == 0 && control & 3 != 3 {
            if control & 0x60 == 0x60 {
                // Break holds TxD low until the control word changes.
                self.rejected |= cassette;
                self.frame = 0;
                self.remaining = 1;
            } else if let Handover::Taken(byte) = self.handover {
                self.handover = Handover::Idle;
                // Cassette export covers 1200 baud, 8N1. The MOS may reset
                // the ACIA between the run-in and the payload, while idle.
                if cassette {
                    self.rejected |= !matches!((ula & 7, control & 0x1f), (5, 0x15) | (4, 0x16));
                }
                (self.frame, self.remaining) = transmit_frame(byte, control);
            }
        }
        // Ready for a byte once the line is idle or sending its last stop bit.
        if self.remaining <= 1
            && self.holding.is_some()
            && self.handover == Handover::Idle
            && control & 3 != 3
        {
            self.handover = Handover::Noticed;
        }
    }

    /// How many of the coming ticks can only count towards the next bit, if
    /// no register changes and the deck neither starts nor stops.
    pub(super) fn quiet_ticks(&self, control: u8, ula: u8, deck_running: bool) -> u64 {
        let cassette = ula & 0xc0 == 0x80 && deck_running;
        if !cassette && (self.active.is_some() || self.leader != 0 || self.rejected) {
            return 0;
        }
        let Some(period) = bit_period(control, ula, cassette) else {
            return u64::MAX;
        };
        if self.phase >= period {
            return 0;
        }
        // A byte is taken from the holding register half-way through a bit.
        let next = if self.handover == Handover::Noticed && self.phase < period / 2 {
            period / 2
        } else {
            period
        };
        ((next - self.phase - 1) / 8) as u64
    }

    /// Advances `ticks` ticks, no more than [`quiet_ticks`](Self::quiet_ticks).
    pub(super) fn skip(&mut self, ticks: u64, control: u8, ula: u8, deck_running: bool) {
        let cassette = ula & 0xc0 == 0x80 && deck_running;
        if bit_period(control, ula, cassette).is_some() {
            self.phase += 8 * ticks as u32;
        }
    }

    /// Standard-rate serial bits from the most recent complete recording.
    pub fn completed(&self) -> Option<&[bool]> {
        if self.active.is_some() || self.rejected {
            return None;
        }
        self.completed.as_deref()
    }
}

/// Ticks of the serial ULA's 16 MHz clock in one bit, or `None` with nothing
/// being sent.
fn bit_period(control: u8, ula: u8, cassette: bool) -> Option<u32> {
    let clock = CLOCK_DIVIDERS[usize::from(ula & 7)];
    match control & 3 {
        0 => Some(clock),
        1 => Some(clock * 16),
        2 => Some(clock * 64),
        // With the ACIA reset, TxD idles high and the cassette ULA continues
        // to emit carrier. Count it in standard CUTS bits.
        _ => cassette.then_some(CLOCK_DIVIDERS[5] * 16),
    }
}

fn transmit_frame(byte: u8, control: u8) -> (u16, u8) {
    let format = (control >> 2) & 7;
    let (data_bits, parity, stop_bits) = match format {
        0 => (7, Some(false), 2),
        1 => (7, Some(true), 2),
        2 => (7, Some(false), 1),
        3 => (7, Some(true), 1),
        4 => (8, None, 2),
        5 => (8, None, 1),
        6 => (8, Some(false), 1),
        _ => (8, Some(true), 1),
    };
    let data = u16::from(byte) & ((1 << data_bits) - 1);
    let mut frame = data << 1;
    let mut length = 1 + data_bits;
    if let Some(odd) = parity {
        frame |= u16::from((data.count_ones() % 2 != 0) ^ odd) << length;
        length += 1;
    }
    frame |= ((1 << stop_bits) - 1) << length;
    (frame, length + stop_bits)
}

#[cfg(test)]
mod tests {
    use super::SerialOutput;

    /// Master ticks in a 1200 baud bit, and in a ten-bit byte.
    const BIT: usize = 1664;
    const BYTE: usize = 10 * BIT;

    fn tick(output: &mut SerialOutput, ticks: usize) {
        for _ in 0..ticks {
            output.tick(0x35, 0x85, true);
        }
    }

    #[test]
    fn an_idle_transmitter_takes_a_byte_half_to_one_and_a_half_bits_after_it_is_written() {
        // The write falls at every sixteenth part of a bit in turn.
        let waits: Vec<usize> = (0..16)
            .map(|part| {
                let mut output = SerialOutput::default();
                tick(&mut output, BIT + part * BIT / 16);
                output.write(0xa3);
                let mut wait = 0;
                while !output.ready() {
                    tick(&mut output, 1);
                    wait += 1;
                }
                wait
            })
            .collect();
        assert_eq!(waits[0], BIT * 3 / 2);
        assert_eq!(waits[15], BIT / 2 + BIT / 16);
        assert!(waits.is_sorted_by(|a, b| a > b));
    }

    #[test]
    fn a_byte_reaches_the_tape_at_the_bit_edge_after_it_is_taken() {
        let mut output = SerialOutput::default();
        output.write(0xa3);
        tick(&mut output, BIT * 3 / 2 - 1);
        assert!(!output.ready());
        tick(&mut output, 1);
        assert!(output.ready());
        assert!(output.completed().is_none());

        tick(&mut output, BIT / 2 + BYTE);
        output.reset_transmitter();
        output.tick(0x03, 0x05, true);
        assert_eq!(output.completed(), Some(tape(2, &[0xa3]).as_slice()));
    }

    #[test]
    fn bytes_kept_waiting_follow_each_other_without_a_gap() {
        let mut output = SerialOutput::default();
        for byte in [0x2a, 0x46] {
            output.write(byte);
            while !output.ready() {
                tick(&mut output, 1);
            }
        }
        tick(&mut output, BIT / 2 + BYTE);
        output.reset_transmitter();
        output.tick(0x03, 0x05, true);
        assert_eq!(output.completed(), Some(tape(2, &[0x2a, 0x46]).as_slice()));
    }

    #[test]
    fn a_reset_in_the_last_stop_bit_keeps_the_byte() {
        // MOS resets the chip as soon as it has taken the padding that
        // follows a block's last byte.
        let mut output = SerialOutput::default();
        for byte in [0x2a, 0x46] {
            output.write(byte);
            while !output.ready() {
                tick(&mut output, 1);
            }
        }
        output.reset_transmitter();
        output.tick(0x03, 0x05, true);
        assert_eq!(output.completed(), Some(tape(2, &[0x2a]).as_slice()));
    }

    /// The bits of some 8N1 bytes after a leader.
    fn tape(leader: usize, bytes: &[u8]) -> Vec<bool> {
        let mut bits = vec![true; leader];
        for byte in bytes {
            bits.push(false);
            bits.extend((0..8).map(|bit| byte >> bit & 1 != 0));
            bits.push(true);
        }
        bits
    }

    #[test]
    fn serial_port_writes_never_record_to_the_cassette_even_with_the_relay_on() {
        let mut output = SerialOutput::default();
        output.write(0xa3);
        for _ in 0..22_000 {
            output.tick(0x35, 0xc5, true);
        }
        assert!(output.ready());
        output.tick(0x15, 0x05, true);
        assert!(output.completed().is_none());
    }
}
