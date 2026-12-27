//! The engine with tiny modules whose output can be worked out by hand.

use rack_graph::*;
use rackkit_core::prelude::*;

#[derive(Params)]
pub struct NoParams {}

/// `N` voices: voice 0 puts out 1 V, voice 1 puts out 2 V and so on.
#[derive(Init)]
pub struct Steps<const N: usize>;

impl<const N: usize> Processor for Steps<N> {
    type Params = NoParams;
    const NAME: &'static str = "Steps";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, N as u8);

    fn process_audio(&mut self, block: &mut AudioBlock, _params: &NoParams) {
        for voice in 0..N {
            block.output(voice).unwrap().fill(voice as f32 + 1.0);
        }
    }
}

impl RackModule for Steps<4> {
    const KEY: &'static str = "steps4";
    const OUTPUTS: &'static [&'static str] = &["out"];
    const VOICING: Voicing = Voicing::Spread(4);
}

impl RackModule for Steps<2> {
    const KEY: &'static str = "steps2";
    const OUTPUTS: &'static [&'static str] = &["out"];
    const VOICING: Voicing = Voicing::Spread(2);
}

#[derive(Params)]
pub struct AddParams {
    #[param(key = "offset", name = "Offset", default = 0.0, min = -5.0, max = 5.0)]
    pub offset: ParamF32,
    #[param(key = "a", name = "A", min = -100.0, max = 100.0)]
    pub a: CvInput,
    #[param(key = "b", name = "B", min = -100.0, max = 100.0)]
    pub b: CvInput,
}

/// a + b + offset
#[derive(Init)]
pub struct Add;

impl Processor for Add {
    type Params = AddParams;
    const NAME: &'static str = "Add";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &AddParams) {
        let (a, b) = (block.cv(&params.a), block.cv(&params.b));
        let offset = params.offset.unsmoothed();
        for (i, sample) in block.output(0).unwrap().iter_mut().enumerate() {
            *sample = a.at(i) + b.at(i) + offset;
        }
    }
}

impl RackModule for Add {
    const KEY: &'static str = "add";
    const OUTPUTS: &'static [&'static str] = &["out"];
}

/// Left gets the input and right gets its negative.
#[derive(Init)]
pub struct Main;

impl Processor for Main {
    type Params = NoParams;
    const NAME: &'static str = "Main";
    const CHANNELS: ChannelLayout = ChannelLayout::new(1, 2);

    fn process_audio(&mut self, block: &mut AudioBlock, _params: &NoParams) {
        for i in 0..block.len() {
            let sample = block.input(0).unwrap()[i];
            block.output(0).unwrap()[i] = sample;
            block.output(1).unwrap()[i] = -sample;
        }
    }
}

impl RackModule for Main {
    const KEY: &'static str = "main";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["left", "right"];
    const VOICING: Voicing = Voicing::Mix;
    const MAIN_OUT: bool = true;
}

#[derive(Params)]
pub struct LogParams {
    #[param(key = "hz", name = "Hz", default = 1.0, min = 1.0, max = 100.0, scale = "log")]
    pub hz: ParamF32,
}

/// Puts out its logarithmic knob, and 1000 more after a note.
#[derive(Init)]
pub struct Log {
    notes: usize,
}

impl Processor for Log {
    type Params = LogParams;
    const NAME: &'static str = "Log";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 1);
    const MIDI_PORTS: MidiPorts = MidiPorts::INPUT;

    fn process_event(&mut self, event: &Event, _params: &LogParams) {
        if let EventKind::Midi(MidiMessage::NoteOn { .. }) = event.kind {
            self.notes += 1;
        }
    }

    fn process_audio(&mut self, block: &mut AudioBlock, params: &LogParams) {
        block.output(0).unwrap().fill(params.hz.unsmoothed() + 1000.0 * self.notes as f32);
    }
}

impl RackModule for Log {
    const KEY: &'static str = "log";
    const OUTPUTS: &'static [&'static str] = &["out"];
}

static CATALOG: &[ModuleKind] = &[
    ModuleKind::of::<Log>(),
    ModuleKind::of::<Steps<4>>(),
    ModuleKind::of::<Steps<2>>(),
    ModuleKind::of::<Add>(),
    ModuleKind::of::<Main>(),
];

fn engine(patch: &Patch) -> Engine {
    Engine::new(patch, CATALOG, 48_000.0).unwrap()
}

fn error(patch: &Patch) -> PatchError {
    Engine::new(patch, CATALOG, 48_000.0).err().expect("the patch must not load")
}

/// Plays one block, whose samples must all be equal, and returns the left sample.
fn step(engine: &mut Engine) -> f32 {
    let (mut left, mut right) = ([9.0; BLOCK], [9.0; BLOCK]);
    engine.process(&mut left, &mut right);
    assert_eq!(left, [left[0]; BLOCK]);
    assert_eq!(right, [-left[0]; BLOCK]);
    left[0]
}

#[test]
fn an_empty_patch_is_silent() {
    let (mut left, mut right) = ([9.0; BLOCK], [9.0; BLOCK]);
    engine(&Patch::default()).process(&mut left, &mut right);
    assert_eq!((left, right), ([0.0; BLOCK], [0.0; BLOCK]));
}

#[test]
fn each_voice_has_its_own_copy_and_the_output_sums_them() {
    let mut patch = Patch::default();
    // the output is first in the patch, so the engine has to sort the modules
    let (main, add, steps) = (patch.add("main"), patch.add("add"), patch.add("steps4"));
    patch.connect((steps, "out"), (add, "a"));
    patch.connect((add, "out"), (main, "in"));
    patch.modules[1].params.insert("offset".into(), 1.0);
    // (1 + 1) + (2 + 1) + (3 + 1) + (4 + 1)
    assert_eq!(step(&mut engine(&patch)), 14.0);
}

#[test]
fn a_mono_cable_feeds_all_voices_and_a_narrow_one_only_its_own() {
    for (narrow, sum) in [("add", 10.0 + 4.0 * 2.0), ("steps2", 10.0 + 1.0 + 2.0)] {
        let mut patch = Patch::default();
        let (wide, narrow) = (patch.add("steps4"), patch.add(narrow));
        let (add, main) = (patch.add("add"), patch.add("main"));
        patch.connect((wide, "out"), (add, "a"));
        patch.connect((narrow, "out"), (add, "b"));
        patch.connect((add, "out"), (main, "in"));
        let mut engine = engine(&patch);
        engine.set_param(narrow, "offset", 2.0);
        assert_eq!(step(&mut engine), sum);
    }
}

#[test]
fn feedback_has_a_delay_of_one_block() {
    let mut patch = Patch::default();
    let (add, main) = (patch.add("add"), patch.add("main"));
    patch.connect((add, "out"), (add, "a"));
    patch.connect((add, "out"), (main, "in"));
    let mut engine = engine(&patch);
    assert!(engine.set_param(add, "offset", 1.0));
    assert_eq!([(); 4].map(|()| step(&mut engine)), [1.0, 2.0, 3.0, 4.0]);
}

#[test]
fn set_param_rejects_what_does_not_exist() {
    let mut patch = Patch::default();
    let add = patch.add("add");
    let mut engine = engine(&patch);
    assert!(!engine.set_param(add, "nope", 1.0));
    assert!(!engine.set_param(add + 1, "offset", 1.0));
    assert!(!engine.set_param(add, "offset", f32::NAN));
}

#[test]
fn a_patch_survives_json() {
    let mut patch = Patch::default();
    let (add, main) = (patch.add("add"), patch.add("main"));
    patch.modules[0].params.insert("offset".into(), 0.1);
    patch.connect((add, "out"), (main, "in"));
    let json = serde_json::to_string(&patch).unwrap();
    assert_eq!(serde_json::from_str::<Patch>(&json).unwrap(), patch);
    // knobs and the chip can be left out by hand
    let short = r#"{"version":1,"modules":[{"id":3,"kind":"add"}],"cables":[]}"#;
    assert_eq!(serde_json::from_str::<Patch>(short).unwrap().modules[0].chip, 0);
}

#[test]
fn broken_patches_say_what_is_wrong() {
    let mut patch = Patch::default();
    let (add, main) = (patch.add("add"), patch.add("main"));
    let good = patch.clone();

    patch.version = 2;
    assert_eq!(error(&patch), PatchError::Version(2));

    patch = good.clone();
    patch.modules[1].id = add;
    assert_eq!(error(&patch), PatchError::DuplicateModule(add));

    patch = good.clone();
    let bad = patch.add("theremin");
    assert_eq!(error(&patch), PatchError::UnknownKind { module: bad, kind: "theremin".into() });

    patch = good.clone();
    patch.modules[0].params.insert("nope".into(), 1.0);
    assert_eq!(error(&patch), PatchError::BadParam { module: add, key: "nope".into() });

    // an input is not an output, and module 9 does not exist
    for (from, to, socket) in [
        ((add, "a"), (main, "in"), Socket::new(add, "a")),
        ((add, "out"), (9, "in"), Socket::new(9, "in")),
    ] {
        patch = good.clone();
        patch.connect(from, to);
        assert_eq!(error(&patch), PatchError::UnknownSocket(socket));
    }

    patch = good;
    patch.connect((add, "out"), (main, "in"));
    patch.connect((add, "out"), (main, "in"));
    assert_eq!(error(&patch), PatchError::InputTaken(Socket::new(main, "in")));
}

#[test]
fn midi_reaches_the_module_once_and_turns_mapped_knobs() {
    let mut patch = Patch::default();
    let (log, main) = (patch.add("log"), patch.add("main"));
    patch.connect((log, "out"), (main, "in"));
    patch.knobs.push(KnobMap { controller: 21, module: log, key: "hz".into() });
    let mut engine = engine(&patch);
    assert_eq!(step(&mut engine), 1.0);

    // the middle of a logarithmic knob from 1 to 100 is 10
    engine.midi(MidiMessage::ControlChange { channel: 3, controller: 21, value: 0.5 });
    engine.midi(MidiMessage::ControlChange { channel: 3, controller: 22, value: 1.0 });
    assert!((step(&mut engine) - 10.0).abs() < 1e-3);

    engine.midi(MidiMessage::NoteOn { note: Note::new(0, 60), velocity: 1.0 });
    assert!((step(&mut engine) - 1010.0).abs() < 1e-3);
    assert!((step(&mut engine) - 1010.0).abs() < 1e-3);
}

#[test]
fn a_knob_map_needs_a_real_knob() {
    let mut patch = Patch::default();
    let main = patch.add("main");
    patch.knobs.push(KnobMap { controller: 1, module: main, key: "hz".into() });
    assert_eq!(error(&patch), PatchError::BadParam { module: main, key: "hz".into() });
}
