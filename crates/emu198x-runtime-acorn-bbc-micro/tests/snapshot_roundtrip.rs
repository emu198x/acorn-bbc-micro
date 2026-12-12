//! Snapshot/restore round-trip coverage for the Acorn BBC Micro runtime.
//!
//! Part of the best-in-class W1 floor: a generic run -> snapshot -> restore ->
//! run-forward-in-lockstep guard, giving CI a fleet-wide "snapshot regression
//! anywhere" tripwire. It leans only on the ROM-free `blank()` constructor and
//! the shared `MachineCore` surface, so it needs no firmware and runs on every
//! push.

use emu198x_runtime_acorn_bbc_micro::{BbcMicroRuntime, Model};
use emu198x_shell::{
    HostIo, MachineCore, MachineTime, NullAudioSink, NullFrameSink, NullTraceSink,
};

const MODEL: Model = Model::BbcModelB;
const WARMUP: u64 = 50_000;
const LOCKSTEP: u64 = 100_000;

fn run_to(runtime: &mut BbcMicroRuntime, target: u64) {
    runtime
        .run_until(
            MachineTime::new(target),
            &mut HostIo {
                input_events: &[],
                frame_sink: &mut NullFrameSink,
                audio_sink: &mut NullAudioSink,
                trace_sink: &mut NullTraceSink,
            },
        )
        .expect("a blank runtime should run without a host-sink error");
}

#[test]
fn snapshot_round_trip_preserves_live_state() {
    let mut runtime = BbcMicroRuntime::blank(MODEL);
    run_to(&mut runtime, WARMUP);

    let snap = runtime.snapshot().expect("blank runtime should snapshot");

    let mut restored = BbcMicroRuntime::blank(MODEL);
    restored.restore(&snap).expect("snapshot should restore");

    assert_eq!(
        restored.time(),
        runtime.time(),
        "restore must preserve time"
    );
    assert_eq!(
        restored
            .snapshot()
            .expect("restored runtime should re-snapshot"),
        snap,
        "restore then re-snapshot must reproduce the bytes exactly",
    );

    // The strong check: run the original and the restored machine forward the
    // same amount. If restore captured the full *live* state (not just a
    // re-serialisable subset), the two stay bit-identical.
    run_to(&mut runtime, LOCKSTEP);
    run_to(&mut restored, LOCKSTEP);
    assert_eq!(
        restored
            .snapshot()
            .expect("restored runtime should re-snapshot"),
        runtime.snapshot().expect("runtime should re-snapshot"),
        "a restored machine must evolve identically to the original",
    );
}

#[test]
fn observing_cpu_slots_does_not_change_the_machine() {
    use std::sync::{Arc, Mutex};
    let mut plain = BbcMicroRuntime::new(
        MODEL,
        include_bytes!("../../../test-data/synthetic-firmware/acorn-bbc-micro.rom").to_vec(),
    )
    .expect("synthetic firmware");
    let mut observed = BbcMicroRuntime::new(
        MODEL,
        include_bytes!("../../../test-data/synthetic-firmware/acorn-bbc-micro.rom").to_vec(),
    )
    .expect("synthetic firmware");
    let ticks = Arc::new(Mutex::new(Vec::new()));
    let captured = Arc::clone(&ticks);
    observed
        .machine_mut()
        .expect("board with firmware")
        .observe_cpu_bus(move |tick, _| {
            captured.lock().expect("trace buffer").push(tick);
        });

    run_to(&mut plain, WARMUP);
    run_to(&mut observed, WARMUP);
    let ticks = ticks.lock().expect("read trace");
    assert!(ticks.len() > 1);
    assert!(ticks.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(
        observed.snapshot().expect("observed"),
        plain.snapshot().expect("plain")
    );
}
