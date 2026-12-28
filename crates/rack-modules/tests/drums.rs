//! Kick, snare and hi-hat.

mod rig;
use rig::*;

const MS: usize = 48;

/// A drum whose triggers are the first switches of a balcony. The balcony's `knob1` is the accent.
struct Drum {
    playing: Playing,
    balcony: u16,
}

impl Drum {
    fn new(kind: &str, params: &[(&str, f32)], triggers: &[&str], accent: Option<f32>) -> Self {
        let mut rig = Rig::default();
        let balcony = rig.add("balcony", &[("knob1", accent.unwrap_or(0.0))]);
        let drum = rig.add(kind, params);
        for (trigger, switch) in triggers.iter().zip(["switch1", "switch2"]) {
            rig.connect((balcony, switch), (drum, trigger));
        }
        if accent.is_some() {
            rig.connect((balcony, "knob1"), (drum, "accent"));
        }
        let mut playing = rig.probe((drum, "out"), None);
        // nothing sounds before the first hit
        assert_eq!(peak(&playing.play(200)), 0.0, "{kind}");
        Self { playing, balcony }
    }

    /// Hits, and returns the sound of the next `ms`.
    fn hit(&mut self, switch: &str, ms: usize) -> Vec<f32> {
        self.playing.0.set_param(self.balcony, switch, 1.0);
        let mut sound = self.playing.play(2);
        self.playing.0.set_param(self.balcony, switch, 0.0);
        sound.extend(self.playing.play(ms - 2));
        sound
    }
}

#[test]
fn every_drum_is_loud_at_once_and_then_silent() {
    for (kind, trigger) in [("kick", "trigger"), ("snare", "trigger"), ("hat", "closed")] {
        let mut drum = Drum::new(kind, &[], &[trigger], None);
        let sound = drum.hit("switch1", 2000);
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
            |accent| peak(&Drum::new(kind, params, &[trigger], Some(accent)).hit("switch1", 100));
        let (soft, hard) = (level(25.0), level(100.0));
        assert!(soft > 0.5 && soft < hard / 2.0, "{kind}: {soft} {hard}");
        assert_eq!(level(0.0), 0.0, "{kind}");
    }
}

#[test]
fn a_kick_falls_to_its_tune() {
    let params = [("tune", 100.0), ("decay", 5000.0), ("punch", 100.0)];
    let sound = Drum::new("kick", &params, &["trigger"], None).hit("switch1", 1200);
    let start = rises(&sound[..50 * MS], 0.0);
    assert!(start > 8, "{start}");
    assert!(rises(&sound[200 * MS..], 0.0).abs_diff(100) <= 1);
}

#[test]
fn a_kick_plays_notes() {
    let mut rig = Rig::default();
    // switch 13 is an octave above switch 1
    let balcony = rig.add("balcony", &[]);
    let kick = rig.add("kick", &[("tune", 100.0), ("decay", 5000.0), ("punch", 0.0)]);
    rig.connect((balcony, "gate"), (kick, "trigger"));
    rig.connect((balcony, "pitch"), (kick, "pitch"));
    let mut playing = rig.probe((kick, "out"), None);
    playing.play(100);
    playing.0.set_param(balcony, "switch13", 1.0);
    playing.play(10);
    assert!(rises(&playing.play(500), 0.0).abs_diff(100) <= 1);
}

#[test]
fn a_second_hit_does_not_click() {
    let params = [("tune", 50.0), ("decay", 5000.0), ("punch", 0.0), ("drive", 0.0)];
    let mut drum = Drum::new("kick", &params, &["trigger"], None);
    // 5 ms is the first top of the wave, the worst moment for a new start
    let mut sound = drum.hit("switch1", 5);
    sound.extend(drum.hit("switch1", 50));
    let jump = sound.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max);
    // without the fade it would be more than 4 V
    assert!(jump < 0.25, "{jump}");
}

#[test]
fn the_wires_make_a_snare_noisy() {
    let turns = |wires: f32| {
        let sound = Drum::new("snare", &[("wires", wires)], &["trigger"], None).hit("switch1", 100);
        rises(&sound, 0.0)
    };
    assert!(turns(0.0) < 30);
    assert!(turns(100.0) > 150);
}

#[test]
fn a_closed_hat_ends_an_open_one() {
    let hat = || Drum::new("hat", &[("open_decay", 2000.0)], &["closed", "open"], None);
    let mut open = hat();
    open.hit("switch2", 100);
    assert!(peak(&open.playing.play(100)) > 1.5);
    let mut choked = hat();
    choked.hit("switch2", 100);
    choked.hit("switch1", 100);
    assert!(peak(&choked.playing.play(100)) < 0.01);
}
