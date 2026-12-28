//! Kick, snare and hi-hat.

mod rig;
use rig::*;

const MS: usize = 48;

/// A drum whose triggers are the first pads.
struct Drum(Playing);

impl Drum {
    /// The accent is in volts.
    fn new(kind: &str, params: &[(&str, f32)], triggers: &[&str], accent: Option<f32>) -> Self {
        let mut rig = Rig::default();
        let pads = rig.add("midi-pads", &[]);
        let drum = rig.add(kind, params);
        for (trigger, pad) in triggers.iter().zip(["pad1", "pad2"]) {
            rig.connect((pads, pad), (drum, trigger));
        }
        if let Some(accent) = accent {
            let accent = rig.volts(accent);
            rig.connect((accent, "out"), (drum, "accent"));
        }
        let mut playing = rig.probe((drum, "out"), None);
        // nothing sounds before the first hit
        assert_eq!(peak(&playing.play(200)), 0.0, "{kind}");
        Self(playing)
    }

    /// Hits, and returns the sound of the next `ms`.
    fn hit(&mut self, pad: u8, ms: usize) -> Vec<f32> {
        self.0.on(pad);
        let mut sound = self.0.play(2);
        self.0.off(pad);
        sound.extend(self.0.play(ms - 2));
        sound
    }
}

#[test]
fn every_drum_is_loud_at_once_and_then_silent() {
    for (kind, trigger) in [("kick", "trigger"), ("snare", "trigger"), ("hat", "closed")] {
        let mut drum = Drum::new(kind, &[], &[trigger], None);
        let sound = drum.hit(PAD1, 2000);
        let loud = peak(&sound[..20 * MS]);
        assert!(loud > 3.5 && loud <= 5.001, "{kind}: {loud}");
        assert!(peak(&sound[1500 * MS..]) < 0.001, "{kind}");
    }
}

#[test]
fn an_accent_makes_a_hit_louder() {
    for (kind, trigger) in [("kick", "trigger"), ("snare", "trigger"), ("hat", "closed")] {
        let params: &[(&str, f32)] = if kind == "kick" { &[("drive", 0.0)] } else { &[] };
        let level =
            |accent| peak(&Drum::new(kind, params, &[trigger], Some(accent)).hit(PAD1, 100));
        let (soft, hard) = (level(1.25), level(5.0));
        assert!(soft > 0.5 && soft < hard / 2.0, "{kind}: {soft} {hard}");
        assert_eq!(level(0.0), 0.0, "{kind}");
    }
}

#[test]
fn a_kick_falls_to_its_tune() {
    let params = [("tune", 100.0), ("decay", 5000.0), ("punch", 100.0)];
    let sound = Drum::new("kick", &params, &["trigger"], None).hit(PAD1, 1200);
    let start = rises(&sound[..50 * MS], 0.0);
    assert!(start > 8, "{start}");
    assert!(rises(&sound[200 * MS..], 0.0).abs_diff(100) <= 1);
}

#[test]
fn a_kick_plays_notes() {
    let mut rig = Rig::default();
    let pads = rig.add("midi-pads", &[]);
    let kick = rig.add("kick", &[("tune", 100.0), ("decay", 5000.0), ("punch", 0.0)]);
    rig.connect((pads, "gate"), (kick, "trigger"));
    rig.connect((pads, "pitch"), (kick, "pitch"));
    let mut playing = rig.probe((kick, "out"), None);
    playing.play(100);
    // an octave above the first pad
    playing.on(PAD1 + 12);
    playing.play(10);
    assert!(rises(&playing.play(500), 0.0).abs_diff(100) <= 1);
}

#[test]
fn a_second_hit_does_not_click() {
    let params = [("tune", 50.0), ("decay", 5000.0), ("punch", 0.0), ("drive", 0.0)];
    let mut drum = Drum::new("kick", &params, &["trigger"], None);
    // 5 ms is the first top of the wave, the worst moment for a new start
    let mut sound = drum.hit(PAD1, 5);
    sound.extend(drum.hit(PAD1, 50));
    let jump = sound.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max);
    // without the fade it would be more than 4 V
    assert!(jump < 0.25, "{jump}");
}

#[test]
fn the_wires_make_a_snare_noisy() {
    let turns = |wires: f32| {
        let sound = Drum::new("snare", &[("wires", wires)], &["trigger"], None).hit(PAD1, 100);
        rises(&sound, 0.0)
    };
    assert!(turns(0.0) < 30);
    assert!(turns(100.0) > 150);
}

#[test]
fn a_closed_hat_ends_an_open_one() {
    let hat = || Drum::new("hat", &[("open_decay", 2000.0)], &["closed", "open"], None);
    let mut open = hat();
    open.hit(PAD2, 100);
    assert!(peak(&open.0.play(100)) > 1.5);
    let mut choked = hat();
    choked.hit(PAD2, 100);
    choked.hit(PAD1, 100);
    assert!(peak(&choked.0.play(100)) < 0.01);
}
