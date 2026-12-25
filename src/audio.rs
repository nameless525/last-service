//! Real-time playback and trailer cue sheets share the same event decisions.
use crate::game::{Enemy, Event, Game, Phase, boss_kind};
use kira::{
    AudioManager, AudioManagerSettings, Decibels, Easing, Frame, Tween,
    backend::Backend,
    effect::compressor::CompressorBuilder,
    sound::static_sound::{StaticSoundData, StaticSoundHandle},
    track::MainTrackBuilder,
};
use sapphire_math::Vec3;
use std::{
    collections::HashMap,
    fs,
    io::{self, Write},
    sync::mpsc::{self, Receiver, TryRecvError},
    time::Duration,
};

const DISTRICT_AUDIO: [(&str, &str); crate::district::NAMES.len()] = [
    ("combat", "incident0"),
    ("combat1", "incident1"),
    ("combat2", "incident2"),
    ("combat3", "incident3"),
    ("combat4", "incident4"),
    ("combat5", "incident5"),
];

const EFFECTS: [&str; 15] = [
    "order", "knocks", "exhale", "impact", "carrier", "clasp", "shotgun", "pistol", "reload",
    "growl", "dash", "boom", "pickup", "click", "splatter",
];
// Keep Hound in slot 28 so older cue sheets play the right recording.
// Subsequent species start at slot 29, one ahead of their archetype IDs.
const VOICES: [&str; crate::game::KIND_COUNT + 1] = [
    "foe00", "foe01", "foe02", "foe03", "foe04", "foe05", "foe06", "foe07", "foe08", "foe09",
    "foe10", "foe11", "foe12", "foe13", "foe14", "foe15", "foe16", "foe17", "foe18", "foe19",
    "foe20", "foe21", "foe22", "foe23", "foe24", "foe25", "foe26", "foe27", "foe28", "foe29",
    "foe30", "foe31", "foe32", "foe33", "foe34", "foe35", "foe36", "foe37", "foe38", "foe39",
    "foe40", "foe41", "foe42", "foe43", "foe44", "foe45", "foe46", "foe47", "foe48", "foe49",
    "foe50", "foe51", "foe52", "foe53", "foe54", "foe55", "foe56", "foe57",
];
// Indexed by release event (52..=61). Keep these short enough for successive
// lanes or rings, independent of the longer encounter call's cooldown.
const ATTACKS: [(&str, f32); 10] = [
    ("attack48", 0.52), // Porter
    ("attack49", 0.55), // Baggage
    ("attack50", 0.50), // Brocade
    ("attack51", 0.62), // Voyeur
    ("attack52", 0.41), // Linen
    ("attack53", 0.56), // Drain
    ("attack54", 0.49), // Lullaby
    ("attack55", 0.58), // Operator
    ("attack56", 0.42), // Threshold
    ("attack57", 0.46), // Heir
];

fn voice(e: &Enemy) -> usize {
    match e.kind {
        20 if e.bound => 28,
        28.. => e.kind as usize + 1,
        _ => e.kind as usize,
    }
}

// Optional effects may be absent in an older installation. Mirror these
// substitutions in tools/mix so silent captures stay portable.
const OPTIONAL: [(&str, &str); 8] = [
    ("land", "reload"),
    ("launch", "dash"),
    ("armor", "click"),
    ("warning", "click"),
    ("carbine", "pistol"),
    ("rifle", "shotgun"),
    ("smg", "pistol"),
    ("magnum", "shotgun"),
];

/// The shipped files are little-endian PCM16. Skip optional RIFF chunks such
/// as LIST and JUNK, including their padding, instead of assuming a fixed header.
fn load(stem: &str) -> anyhow::Result<StaticSoundData> {
    let bytes = fs::read(crate::asset(&format!("audio/{stem}.wav")))?;
    anyhow::ensure!(
        bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE"),
        "bad RIFF header"
    );
    let mut chunks = &bytes[12..];
    let mut fmt = None;
    let mut data = None;
    while chunks.len() >= 8 {
        let n = u32::from_le_bytes(chunks[4..8].try_into()?) as usize;
        let chunk = chunks
            .get(8..8 + n)
            .ok_or_else(|| anyhow::anyhow!("short WAV chunk"))?;
        match &chunks[..4] {
            b"fmt " if n >= 16 => fmt = Some(chunk),
            b"data" => data = Some(chunk),
            _ => {}
        }
        chunks = chunks.get(8 + n + (n & 1)..).unwrap_or_default();
    }
    let fmt = fmt.ok_or_else(|| anyhow::anyhow!("missing WAV format"))?;
    let data = data.ok_or_else(|| anyhow::anyhow!("missing PCM data"))?;
    let channels = u16::from_le_bytes(fmt[2..4].try_into()?) as usize;
    let sample_rate = u32::from_le_bytes(fmt[4..8].try_into()?);
    anyhow::ensure!(
        fmt[0..2] == [1, 0]
            && fmt[14..16] == [16, 0]
            && (1..=2).contains(&channels)
            && sample_rate > 0
            && data.len() >= channels * 2,
        "expected mono or stereo PCM16"
    );
    if stem.starts_with("foe") || stem.starts_with("attack") || stem == "splatter" {
        anyhow::ensure!(
            channels == 1 && sample_rate == 48_000,
            "expected a mono 48 kHz creature effect"
        );
    }
    let sample = |b: &[u8]| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0;
    let frames = data
        .chunks_exact(2 * channels)
        .map(|b| Frame::new(sample(b), sample(&b[b.len() - 2..])))
        .collect();
    Ok(StaticSoundData {
        sample_rate,
        frames,
        settings: Default::default(),
        slice: None,
    })
}

fn db(gain: f32) -> f32 {
    20.0 * gain.max(0.001).log10()
}

/// Check the installed recordings even on a test machine with no sound card.
pub fn verify_assets() -> anyhow::Result<()> {
    use anyhow::Context;
    let mut count = 0;
    for stem in EFFECTS
        .into_iter()
        .chain(VOICES)
        .chain(ATTACKS.map(|(stem, _)| stem))
        .chain(OPTIONAL.map(|(stem, _)| stem))
        .chain(
            DISTRICT_AUDIO
                .into_iter()
                .flat_map(|(song, cue)| [song, cue]),
        )
        .chain(["rain", "dread"])
    {
        load(stem).with_context(|| format!("reading audio/{stem}.wav"))?;
        count += 1;
    }
    report!("Decoded {count} audio files");
    Ok(())
}

fn fade(ms: u64) -> Tween {
    Tween {
        duration: Duration::from_millis(ms),
        ..Default::default()
    }
}

#[derive(Default)]
struct Music {
    district: Option<u8>,
    pending: Option<Receiver<Option<StaticSoundData>>>,
    playing: Option<StaticSoundHandle>,
}

impl Music {
    fn select(&mut self, district: Option<u8>) {
        if self.district == district {
            return;
        }
        self.district = district;
        // Dropping a receiver discards a stale result, including on a fast
        // return to the menu. Never decode a whole song on the game thread.
        self.pending = None;
        let Some(id) = district else {
            if let Some(mut outgoing) = self.playing.take() {
                outgoing.stop(fade(1000));
            }
            return;
        };
        let stem = DISTRICT_AUDIO[id as usize].0;
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        let _ = std::thread::Builder::new()
            .name("score".into())
            .spawn(move || {
                let song = load(stem).or_else(|err| {
                    report!("Audio {stem}: {err}");
                    if id == 0 { Err(err) } else { load("combat") }
                });
                let _ = tx.send(song.ok());
            });
    }

    fn update(&mut self, device: &mut AudioManager<impl Backend>, gain: f32) {
        let Some(rx) = &self.pending else { return };
        let song = match rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            result => result.ok().flatten(),
        };
        self.pending = None;
        let Some(song) = song else { return };
        // Kira interpolates decibels. Opposing fourth-power curves keep both
        // tracks near -3.8 dB at the midpoint instead of dipping to -30 dB.
        let crossfade = |easing| Tween {
            easing,
            ..fade(1500)
        };
        let incoming = song
            .loop_region(..)
            .volume(db(gain))
            .fade_in_tween(crossfade(Easing::OutPowi(4)));
        if let Ok(handle) = device.play(incoming)
            && let Some(mut outgoing) = self.playing.replace(handle)
        {
            outgoing.stop(crossfade(Easing::InPowi(4)));
        }
    }
}

struct Playback {
    device: AudioManager,
    samples: HashMap<&'static str, StaticSoundData>,
    rain: Option<StaticSoundHandle>,
    music: Music,
    departing: bool,
    dread: Option<StaticSoundHandle>,
    master: f32,
    levels: Beds,
}

#[derive(Clone, Copy, Default)]
struct Beds {
    rain: f32,
    music: f32,
    dread: f32,
}

impl Beds {
    fn levels(g: &Game, frame: u64, next: &Cooldowns) -> Self {
        if matches!(g.phase, Phase::Dead | Phase::Upgrade) {
            return Self {
                rain: 0.72,
                music: 0.04,
                dread: if g.phase == Phase::Dead { 0.38 } else { 0.06 },
            };
        }
        // Quantize the envelope so changes in distance don't reset the
        // underlying transitions every tick.
        let fear = (g.terror.clamp(0., 1.) * 12.).round() / 12.;
        let mut levels = Self {
            rain: 0.65 - 0.31 * fear,
            dread: if frame < next.battle || g.phase == Phase::Boss {
                0.21 + 0.16 * fear
            } else {
                0.29 + 0.27 * fear
            },
            music: if g.phase == Phase::Boss {
                0.48
            } else if frame < next.battle {
                0.38
            } else {
                // Leave space for footfalls and distant breathing during a hunt.
                0.113 - 0.093 * fear
            },
        };
        if frame < next.hush {
            levels.music *= 0.19;
            levels.rain *= 0.52;
        } else if g.slow > 0. {
            levels.music *= 0.44;
            levels.rain *= 0.34;
        } else if frame < next.duck {
            levels.music *= 0.56;
            levels.rain *= 0.78;
        }
        levels
    }
}

impl Playback {
    fn open() -> Option<Self> {
        let limiter = CompressorBuilder::new()
            .threshold(-3.0)
            .ratio(16.0)
            .attack_duration(Duration::ZERO)
            .release_duration(Duration::from_millis(75));
        let mut device: AudioManager = AudioManager::new(AudioManagerSettings {
            main_track_builder: MainTrackBuilder::new()
                .volume(Decibels::SILENCE)
                .with_effect(limiter),
            ..Default::default()
        })
        .map_err(|err| report!("No audio output available: {err}"))
        .ok()?;
        let read = |stem| {
            load(stem)
                .map_err(|err| report!("Audio {stem}: {err}"))
                .ok()
        };
        let mut start = |stem| {
            device
                .play(read(stem)?.loop_region(..).volume(Decibels::SILENCE))
                .ok()
        };
        let rain = start("rain");
        let dread = start("dread");
        let mut samples: HashMap<_, _> = EFFECTS
            .into_iter()
            .chain(ATTACKS.map(|(stem, _)| stem))
            .filter_map(|stem| Some((stem, read(stem)?)))
            .collect();
        for stem in VOICES {
            if let Some(sound) = read(stem).or_else(|| samples.get("growl").cloned()) {
                samples.insert(stem, sound);
            }
        }
        for (stem, fallback) in OPTIONAL
            .into_iter()
            .chain(DISTRICT_AUDIO.map(|(_, incident)| (incident, "warning")))
        {
            if let Some(sound) = load(stem).ok().or_else(|| samples.get(fallback).cloned()) {
                samples.insert(stem, sound);
            }
        }
        Some(Self {
            device,
            samples,
            rain,
            music: Music::default(),
            departing: false,
            dread,
            master: -1.,
            levels: Beds::default(),
        })
    }

    fn mix(
        &mut self,
        master: f32,
        combat: bool,
        game: Option<&Game>,
        frame: u64,
        next: &Cooldowns,
    ) {
        // The departure cutscene and upgrade screen don't tick the game.
        // Carry the quiet outgoing loop through both until the next district.
        if let Some(g) = game {
            self.departing = g.phase == Phase::Upgrade;
            if combat || self.departing {
                self.music.select(Some(g.map.id));
            }
        }
        let target = match game {
            _ if !combat && !self.departing => Beds {
                rain: 0.83,
                music: 0.,
                dread: 0.24,
            },
            Some(g) => Beds::levels(g, frame, next),
            // A boss reveal or death cutscene can continue across inactive ticks.
            None => self.levels,
        };
        if target.music == 0. {
            self.music.select(None);
        }
        self.music.update(&mut self.device, target.music);
        if master != self.master {
            self.device.main_track().set_volume(db(master), fade(45));
            self.master = master;
        }
        if target.rain != self.levels.rain
            && let Some(handle) = &mut self.rain
        {
            handle.set_volume(db(target.rain), fade(450));
        }
        if target.dread != self.levels.dread
            && let Some(handle) = &mut self.dread
        {
            let ms = if target.dread > self.levels.dread {
                580
            } else {
                2100
            };
            handle.set_volume(db(target.dread), fade(ms));
        }
        if target.music != self.levels.music
            && let Some(handle) = &mut self.music.playing
        {
            let ms = if target.music > self.levels.music {
                920
            } else if frame < next.hush.max(next.duck) {
                110
            } else {
                360
            };
            handle.set_volume(db(target.music), fade(ms));
        }
        self.levels = target;
    }
}

struct Cue {
    tick: u64,
    stem: &'static str,
    gain: f32,
    rate: f32,
    pan: f32,
}

#[derive(Default)]
struct Cooldowns {
    listening: bool,
    call: u64,
    arrival: u64,
    accent: u64,
    tail: u64,
    duck: u64,
    warning: u64,
    blast: u64,
    movement: u64,
    pickup: u64,
    battle: u64,
    hush: u64,
    pursuit: u64,
    hit: u64,
    burst: u64,
}

pub struct Audio {
    live: Option<Playback>,
    cues: Vec<Cue>,
    frame: u64,
    voice_ready: [u64; VOICES.len()],
    next: Cooldowns,
}

impl Audio {
    pub fn new(silent: bool) -> Self {
        Self {
            live: if silent { None } else { Playback::open() },
            cues: Vec::new(),
            frame: 0,
            voice_ready: [0; VOICES.len()],
            next: Cooldowns::default(),
        }
    }

    fn cue(&mut self, stem: &'static str, gain: f32, rate: f32, pan: f32) {
        let pan = pan.clamp(-0.85, 0.85);
        if let Some(live) = &mut self.live
            && let Some(sample) = live.samples.get(stem)
        {
            let _ = live.device.play(
                sample
                    .volume(db(gain))
                    .playback_rate(rate as f64)
                    .panning(pan),
            );
        }
        // Keep master gain out of the edit so muted captures have usable levels.
        if self.live.is_some() {
            return;
        }
        self.cues.push(Cue {
            tick: self.frame,
            stem,
            gain,
            rate,
            pan,
        });
    }

    pub fn picture(&mut self, mode: crate::Mode, night: u32, age: u32) {
        use crate::Mode::{Depart, Intro};
        match (mode, night, age) {
            (Intro, _, 2) => self.cue("carrier", 0.08, 1., -0.38),
            (Intro, _, 6) => self.cue("order", 0.78, 1., -0.09),
            (Intro, _, 169) => self.cue("incident0", 0.56, 0.94, 0.32),
            (Intro, _, 367) => self.cue("clasp", 0.16, 0.72, 0.18),
            (Intro, _, 540) => self.cue("exhale", 0.21, 1., -0.13),
            (Depart, 1 | 4 | 6, 222) => self.cue("knocks", 0.44, 1., 0.3),
            (Depart, 3, 366) => self.cue("clasp", 0.67, 0.93, -0.18),
            (Depart, 6, 420) => {
                self.cue("clasp", 0.63, 0.74, -0.26);
                self.cue("incident0", 0.34, 0.64, 0.41);
            }
            (Depart, 2 | 5, 178) => self.cue("carrier", 0.18, 0.76, 0.19),
            _ => {}
        }
    }

    pub fn select(&mut self, confirm: bool) {
        self.cue(
            "click",
            if confirm { 0.28 } else { 0.14 },
            if confirm { 1.03 } else { 1.4 },
            0.,
        );
    }

    pub fn tick(&mut self, game: Option<&Game>, volume: f32, combat: bool) {
        if let Some(g) = game {
            self.events(g, combat);
        } else if !combat {
            self.voice_ready.fill(0);
            self.next = Cooldowns::default();
        }
        if let Some(live) = &mut self.live {
            live.mix(volume.clamp(0., 1.), combat, game, self.frame, &self.next);
        }
        self.frame += 1;
    }

    fn call(&mut self, slot: usize, gain: f32, rate: f32, pan: f32, featured: bool) {
        // A reveal can interrupt the decaying end of a previous call. Keep the
        // next interruption behind that tail, even for a crowd of new species.
        let overlap = self.frame < self.next.tail;
        self.cue(
            VOICES[slot],
            gain * if overlap { 0.84 } else { 1. },
            rate,
            pan,
        );
        let tail = self.frame + (210. / rate).ceil() as u64;
        // Finishing a terminal can introduce the next hunter immediately
        // after the marked one dies. Let its call take over on the tail.
        self.next.arrival = self.next.tail.max(self.frame + 78);
        self.next.accent = if featured { tail } else { self.next.arrival };
        self.next.tail = tail;
        self.next.call = self.next.tail + 28 + self.frame % 43;
        self.voice_ready[slot] = self.frame + if featured { 450 } else { 635 } + self.frame % 127;
        self.next.duck = self.frame + 126;
        if featured {
            self.next.hush = self.frame + 108;
        }
    }

    fn threats(&mut self, g: &Game, variation: f32, heavy: bool) {
        if self.frame < self.next.arrival {
            return;
        }
        // Leave room for a newly marked hunter or a reveal during the last
        // stretch to a terminal. Ordinary calls resume if the fight drags on.
        let charging = g.phase == Phase::Power
            && g.defense.map_or_else(
                || g.powered() > 0 && g.pos.distance(g.target()) < 12.,
                |d| d.remaining == 0,
            );
        let (sin, cos) = g.yaw.sin_cos();
        let mut best = None;
        for e in &g.enemies {
            let slot = voice(e);
            let ready = self.voice_ready[slot];
            if e.kind == 31 || e.dead > 0. || e.hp <= 0. || self.frame < ready {
                continue;
            }
            // Hazard IDs are not enemy kinds. Follow the real source, including
            // offscreen attackers and flyers, even for a cast aimed elsewhere.
            let delta = e.pos - g.pos;
            let d = delta.length();
            let windup = e.attack > 0. && e.attack < 0.7;
            let featured = e.is_boss() || e.bound || e.kind >= 25;
            let stalker = matches!(e.kind, 19..=21) || e.is_elite();
            let radius = if featured {
                26.
            } else if stalker || windup {
                19.
            } else if matches!(e.kind, 4..=6 | 10..=11 | 13) {
                15.
            } else {
                10.
            };
            if d >= radius {
                continue;
            }
            let fresh = ready == 0 || self.frame >= ready + 600;
            if (charging || self.frame < self.next.accent) && !(fresh && featured) {
                continue;
            }
            let debut = fresh && (featured || stalker);
            let lead = if windup { 72 } else { 0 };
            if !debut && (heavy || self.frame + lead < self.next.call) {
                continue;
            }
            let behind = delta.x * sin - delta.z * cos < 0.;
            // Reserve the foreground for first encounters, then committed
            // attacks. Rotate through quieter species before repeating one.
            let priority = (
                debut && featured,
                debut,
                windup,
                fresh,
                featured || stalker,
                std::cmp::Reverse(ready),
                behind,
            );
            if best.is_some_and(|(rank, dist, _, _, _, _)| {
                priority < rank || priority == rank && d >= dist
            }) {
                continue;
            }
            let gain = if featured {
                0.56
            } else if stalker || windup {
                0.48
            } else {
                0.40
            };
            let gain = gain * (1. - 0.56 * d / radius) * if behind { 1.10 } else { 1. };
            let pan = 0.78 * (delta.x * cos + delta.z * sin) / d.max(1.);
            best = Some((priority, d, slot, gain, pan, featured));
        }
        if let Some((_, _, slot, gain, pan, featured)) = best {
            self.call(slot, gain, variation, pan, featured);
        }
    }

    // Hush's voice tells the player exactly when to stop firing. Reserve the
    // windup for this cue and let it break through ordinary crowd cooldowns.
    fn listening(&mut self, g: &Game, pan: impl Fn(Vec3) -> f32) -> bool {
        let caster = g
            .enemies
            .iter()
            .filter(|e| {
                e.kind == 31
                    && e.hp > 0.
                    && e.dead == 0.
                    && e.casting
                    && e.stage == 0
                    && e.attack > 0.
                    && e.attack < 0.7
            })
            .max_by(|a, b| a.attack.total_cmp(&b.attack));
        let Some(e) = caster else {
            self.next.listening = false;
            return false;
        };
        self.next.hush = self.next.hush.max(self.frame + 12);
        let listening = e.attack >= 0.30;
        if listening && !self.next.listening {
            let gain = (0.62 - e.pos.distance(g.pos) * 0.011).clamp(0.28, 0.59);
            self.call(voice(e), gain, 1., pan(e.pos), true);
        }
        self.next.listening = listening;
        true
    }

    fn events(&mut self, g: &Game, combat: bool) {
        let (sin, cos) = g.yaw.sin_cos();
        let right = |v: Vec3| v.x * cos + v.z * sin;
        let distance = |p: Vec3| (p - g.pos).length();
        let pan = |p: Vec3| 0.78 * right(p - g.pos) / distance(p).max(1.);
        // Keep repeated shots distinct without changing the simulation's RNG stream.
        let variation = 0.965 + ((self.frame * 37) % 71) as f32 * 0.001;
        let speed = if g.slow > 0. { 0.84 } else { 1. };
        let mut hit = None;
        let mut movement = None;
        let mut pickup = None;
        let mut warning = None;
        let mut blast = None;
        let mut heavy = false;
        for &event in &g.events {
            match event {
                Event::Haunt { pos, cue } => {
                    let (sound, gain) = match cue {
                        0 => ("knocks", 0.38),
                        1 => ("exhale", 0.50),
                        2 => ("impact", 0.64),
                        _ => ("carrier", 0.26),
                    };
                    self.next.hush = self.next.hush.max(self.frame + 98);
                    self.cue(sound, gain, variation, pan(pos));
                }
                Event::District => {
                    self.cue(DISTRICT_AUDIO[g.map.id as usize].1, 0.56, 1., 0.);
                }
                Event::Shot { weapon, .. } => {
                    let (stem, gain) = match weapon {
                        1 => ("pistol", 0.78),
                        2 => ("carbine", 0.70),
                        3 => ("rifle", 0.90),
                        4 => ("smg", 0.75),
                        5 => ("magnum", 0.92),
                        _ => ("shotgun", 0.90),
                    };
                    // Keep the first transient of a volley clear. Back off
                    // subsequent rounds while street reflections overlap.
                    let trim = if self.frame < self.next.burst {
                        match weapon {
                            2 => 0.84,
                            4 => 0.90,
                            _ => 1.,
                        }
                    } else {
                        1.
                    };
                    self.cue(stem, gain * trim, variation * speed, 0.07);
                    self.next.burst = self.frame + 14;
                    self.next.battle = self.frame + 168;
                }
                // One impact accent per trigger, even on a multi-target shotgun blast.
                Event::Impact { .. } => {}
                Event::Hit {
                    pos,
                    zone,
                    kill,
                    damage,
                    ..
                } => {
                    // Explosive area damage can emit hundreds of hits. Its
                    // parent blast or discharge already has a dedicated cue.
                    if zone == 5 {
                        continue;
                    }
                    let priority = (kill, matches!(zone, 2..=4), damage);
                    if hit.is_none_or(|(best, _, _)| priority > best) {
                        hit = Some((priority, pos, zone));
                    }
                }
                Event::Jump | Event::Pad | Event::Land | Event::Climb => {
                    // A pad can immediately relaunch the player on contact.
                    let priority = match event {
                        Event::Pad => 4,
                        Event::Climb => 3,
                        Event::Jump => 2,
                        _ => 1,
                    };
                    if movement.is_none_or(|(best, _)| priority > best) {
                        movement = Some((priority, event));
                    }
                }
                // Summoners and medics announce their action on release.
                Event::Warning { kind: 6 | 11, .. } => {}
                Event::Warning { pos, kind } | Event::Blast { pos, kind } => {
                    let nearest = if matches!(event, Event::Warning { .. }) {
                        &mut warning
                    } else {
                        &mut blast
                    };
                    let d = distance(pos);
                    if nearest.is_none_or(|(best, _, _)| d < best) {
                        *nearest = Some((d, pos, kind));
                    }
                }
                Event::Shell => self.cue("reload", 0.68, variation * speed, 0.21),
                Event::Discharge => {
                    heavy = true;
                    self.next.battle = self.frame + 168;
                    self.cue("boom", 0.76, 0.76, 0.);
                    self.cue("pickup", 0.48, 0.69, 0.);
                }
                Event::Swap => self.cue("click", 0.50, 1.06, 0.11),
                Event::Dash => {
                    self.cue("dash", 0.52, speed, 0.48 * right(g.dash_dir));
                    self.next.movement = self.frame + 5;
                }
                Event::Perfect => {
                    self.cue("pickup", 0.43, 0.76, 0.);
                    self.next.pickup = self.frame + 20;
                }
                Event::Hurt { from } => {
                    if !heavy && g.phase != Phase::Dead {
                        self.cue("boom", 0.46, 1.25, pan(from));
                    }
                    heavy = true;
                    self.next.battle = self.frame + 168;
                }
                Event::Pickup { pos, health } => {
                    if pickup.is_none() || health {
                        pickup = Some((pos, health));
                    }
                }
                Event::Power { pos } => {
                    if !g.events.iter().any(|e| matches!(e, Event::Boss { .. })) {
                        self.cue("boom", 0.37, 1.12, pan(pos));
                    }
                    heavy = true;
                    self.cue("pickup", 0.48, 0.91, pan(pos));
                }
                Event::Boss { pos } => {
                    heavy = true;
                    self.cue("boom", 0.43, 0.80, 0.);
                    let slot = g
                        .boss()
                        .map(voice)
                        .unwrap_or_else(|| boss_kind(g.map.id) as usize);
                    // A cinematic cut may reveal a boss already audible in the preceding frames.
                    if self.frame >= self.voice_ready[slot] {
                        self.call(slot, 0.56, 1., pan(pos), true);
                    }
                    self.next.hush = self.frame + 116;
                }
                Event::Exit => {
                    self.cue("pickup", 0.47, 1.07, 0.);
                    self.next.pickup = self.frame + 20;
                }
                Event::Clear => self.cue("dash", 0.45, 0.72, 0.),
                Event::Death => {
                    heavy = true;
                    self.cue("boom", 0.58, 0.59, 0.);
                }
            }
        }
        // Separate footfalls for the marked pursuer. Leave the centre open
        // for the player and track the bearing even while the camera turns.
        if combat
            && self.frame >= self.next.pursuit
            && let Some(h) = g.marked()
        {
            let d = distance(h.pos);
            if d < 18. && h.attack == 0. && h.gait.blend > 0.35 {
                let near = (1. - d / 18.).clamp(0., 1.);
                let (interval, pitch, weight) = match h.kind {
                    20 => (16, 1.18, 0.29),
                    22 => (28, 0.72, 0.42),
                    23 => (25, 0.93, 0.31),
                    _ => (30, 0.81, 0.38),
                };
                self.cue(
                    "land",
                    (0.035 + near * near * weight) * h.gait.blend,
                    pitch * variation * speed,
                    pan(h.pos),
                );
                self.next.pursuit = self.frame + interval;
            }
        }
        if g.movement.plant != 0. && movement.is_none() && self.frame >= self.next.movement {
            let load = (g.movement.cadence / 8.6).min(1.);
            self.cue(
                "land",
                0.076 + 0.087 * load,
                variation * (1.11 + load * 0.21 + g.movement.plant * 0.047),
                g.movement.plant * 0.13,
            );
            self.next.movement = self.frame + 5;
        }
        if self.frame >= self.next.movement
            && let Some((_, event)) = movement
        {
            let (stem, gain, rate) = match event {
                Event::Pad => ("launch", 0.56, 0.94),
                Event::Jump => ("launch", 0.17, 1.38),
                Event::Land => ("land", 0.16 + g.movement.land.clamp(0., 1.) * 0.39, 0.94),
                _ => ("land", 0.27, 1.26),
            };
            self.cue(stem, gain, rate * variation * speed, 0.);
            self.next.movement = self.frame + 7;
        }
        if !heavy
            && self.frame >= self.next.pickup
            && let Some((pos, health)) = pickup
        {
            self.cue("pickup", 0.35, if health { 1. } else { 1.24 }, pan(pos));
            self.next.pickup = self.frame + 10;
        }
        if self.frame >= self.next.blast
            && let Some((d, pos, kind)) = blast
            && d < 36.
            && (!heavy || matches!(kind, 32..=38 | 40..=61) && g.phase != Phase::Dead)
        {
            // Cast releases share this event with explosives. Reserve deep
            // booms for the brute, bloater and exploding drums.
            let (stem, gain, rate) = match kind {
                40 => ("launch", 0.46, 1.45),
                41 => ("land", 0.46, 0.59),
                42 => ("dash", 0.55, 0.76),
                43 => ("armor", 0.47, 1.36),
                44 => ("impact", 0.46, 1.13),
                45 => ("foe41", 0.36, 1.45),
                46 => ("clasp", 0.44, 1.7),
                47 => ("exhale", 0.4, 1.33),
                48 => ("land", 0.56, 1.2),
                49 => ("dash", 0.46, 0.64),
                50 => ("clasp", 0.41, 0.88),
                51 => ("carrier", 0.47, 1.48),
                52..=61 => {
                    let (stem, gain) = ATTACKS[(kind - 52) as usize];
                    (stem, gain, 1.)
                }
                2 | 8 | 15 | 19 | 23 => ("boom", 0.49, 0.91),
                5 | 10 => ("boom", 0.29, 1.46),
                6 | 24 => ("dash", 0.26, 0.81),
                29 => ("armor", 0.38, 0.76),
                30 => ("dash", 0.45, 1.35),
                31 => ("boom", 0.43, 0.90),
                32 => ("land", 0.50, 0.68), // Hart, hands erupting from the floor
                33 => ("dash", 0.43, 0.66), // Lure, sustained inrush
                34 => ("launch", 0.38, 1.18), // Choir, one accent per wave
                35 => ("dash", 0.47, 0.97), // Hush reacts to gunfire
                36 => ("armor", 0.48, 1.57), // Medusa, electrical arc
                37 => ("land", 0.47, 0.91), // Crooked, impact
                38 => ("launch", 0.40, 0.61), // Rat King releases the swarm
                11 | 17 | 20 => ("launch", 0.31, 0.75),
                12 | 18 => ("armor", 0.46, 0.74),
                13 | 16 | 21 => ("dash", 0.40, 0.76),
                22 | 25 => ("warning", 0.20, 0.65),
                _ => ("boom", 0.36, 1.14),
            };
            self.cue(
                stem,
                gain * (1. - d / 36.).powi(2) * if heavy { 0.65 } else { 1. },
                rate * variation * speed,
                pan(pos),
            );
            self.next.blast = self.frame + 16;
            heavy |= stem == "boom" && d < 14.;
        }
        if let Some(((kill, _, damage), pos, zone)) = hit
            && (kill || self.frame >= self.next.hit)
        {
            // Keep the metal feedback on shields. Soft tissue has a single
            // wet accent, dropping in pitch on a lethal or heavy hit.
            let weight = (damage as f32 / 120.).min(1.);
            let gain = if kill { 0.48 } else { 0.18 + weight * 0.14 };
            let drop = 0.13 * weight + if kill { 0.11 } else { 0. };
            let (stem, gain, rate) = match zone {
                1 => ("splatter", gain * 0.83, 1.32 - drop),
                2 => ("splatter", gain + 0.12, 1.16 - drop),
                3 => ("armor", 0.56, 1.37),
                4 => ("armor", 0.51, 0.91),
                _ => ("splatter", gain, 0.99 - drop),
            };
            self.cue(stem, gain, rate * variation * speed, pan(pos));
            self.next.hit = self.frame + 10;
        }
        if self.frame >= self.next.warning
            && let Some((d, pos, kind)) = warning
            && (d < 12. || matches!(kind, 29..=38 | 40..=61) && d < 23.)
            && g.phase != Phase::Dead
        {
            let rate = match kind {
                8 | 14 | 32 | 52 => 0.84,
                33 | 58 => 0.68,
                10 | 34 | 53 => 1.16,
                36 | 55 => 1.36,
                37 | 57 => 0.94,
                38 | 54 => 0.76,
                56 => 1.08,
                59 => 1.23,
                60 => 0.89,
                61 => 0.73,
                _ => 1.0,
            };
            let range = if matches!(kind, 29..=38 | 40..=61) {
                28.
            } else {
                14.
            };
            self.cue(
                "warning",
                0.27 * (1. - d / range),
                rate * variation,
                pan(pos),
            );
            self.next.warning = self.frame + 37;
        }
        if combat && !matches!(g.phase, Phase::Dead | Phase::Upgrade) && !self.listening(g, pan) {
            self.threats(g, variation, heavy);
        }
    }

    fn write_sheet(&self, mut out: impl Write) -> io::Result<()> {
        writeln!(out, "# ticks\t{}", self.frame)?;
        writeln!(out, "seconds\tstem\tgain\trate\tpan")?;
        for c in &self.cues {
            writeln!(
                out,
                "{:.7}\t{}\t{:.6}\t{:.6}\t{:.6}",
                c.tick as f64 / 60.,
                c.stem,
                c.gain,
                c.rate,
                c.pan
            )?;
        }
        out.flush()
    }

    pub fn export(&self, path: &str) {
        let write = || self.write_sheet(io::BufWriter::new(fs::File::create(path)?));
        if let Err(err) = write() {
            report!("Could not write audio cues to {path}: {err}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kira::backend::mock::{MockBackend, MockBackendSettings};

    #[test]
    fn creature_recordings_play_and_fit_the_scheduled_tail() {
        let mut device = AudioManager::<MockBackend>::new(AudioManagerSettings {
            backend_settings: MockBackendSettings {
                sample_rate: 48_000,
            },
            internal_buffer_size: 480,
            ..Default::default()
        })
        .unwrap();
        for stem in VOICES
            .into_iter()
            .chain(ATTACKS.map(|(stem, _)| stem))
            .chain(["splatter"])
        {
            let take = load(stem).unwrap_or_else(|err| panic!("{stem}: {err}"));
            assert!(take.frames.len() <= 168_000, "{stem} exceeds 3.5 s");
            assert!(
                take.frames.iter().any(|f| f.left.abs() > 0.01),
                "{stem} silent"
            );
            device.play(take).unwrap();
            for block in 0..352 {
                device.backend_mut().on_start_processing();
                device.backend_mut().process();
                if block == 0 {
                    assert_eq!(device.main_track().num_sounds(), 1, "{stem}");
                }
            }
            assert_eq!(device.main_track().num_sounds(), 0, "{stem}");
        }
    }

    #[test]
    fn lethal_hit_breaks_through_the_hit_cooldown_with_a_deeper_accent() {
        let mut game = Game::new(1);
        let mut audio = Audio::new(true);
        for (damage, kill) in [(15, false), (30, false), (120, true)] {
            game.events = vec![Event::Hit {
                pos: game.pos,
                zone: 2,
                head: true,
                kill,
                damage,
            }];
            audio.tick(Some(&game), 0., false);
        }
        assert_eq!(audio.cues.len(), 2);
        assert!(audio.cues.iter().all(|c| c.stem == "splatter"));
        assert_eq!(audio.cues[1].tick, 2);
        assert!(audio.cues[1].rate < audio.cues[0].rate);
        assert!(audio.cues[1].gain > audio.cues[0].gain);
    }

    #[test]
    fn silent_replay_exports_a_distinct_stem_for_every_voice() {
        let mut g = Game::new(1);
        let mut replay = |volume| {
            let mut audio = Audio::new(true);
            for i in 0..VOICES.len() as u8 {
                let kind = match i {
                    28 => 20,
                    29.. => i - 1,
                    _ => i,
                };
                let mut e = Enemy::new(kind, g.pos - Vec3::X * 5.);
                e.bound = i == 28;
                if kind == 31 {
                    e.casting = true;
                    e.attack = 0.3;
                }
                g.enemies = vec![e];
                audio.tick(Some(&g), volume, true);
                audio.tick(None, volume, false);
            }
            let mut sheet = Vec::new();
            audio.write_sheet(&mut sheet).unwrap();
            String::from_utf8(sheet).unwrap()
        };
        let sheet = replay(0.);
        assert_eq!(sheet, replay(1.));
        let mut lines = sheet.lines();
        assert_eq!(
            lines.next().unwrap(),
            format!("# ticks\t{}", VOICES.len() * 2)
        );
        assert_eq!(lines.next(), Some("seconds\tstem\tgain\trate\tpan"));
        for i in 0..VOICES.len() {
            let row: Vec<_> = lines.next().unwrap().split('\t').collect();
            assert_eq!(row[0], format!("{:.7}", i as f64 / 30.));
            assert_eq!(row[1], format!("foe{i:02}"));
            assert!(row[2].parse::<f32>().unwrap() > 0.);
            assert!(row[4].parse::<f32>().unwrap() < 0.);
        }
        assert!(lines.next().is_none());
    }

    #[test]
    fn hush_announces_each_listening_window_even_during_another_call() {
        use crate::{game::DT, horde::chase};
        let mut g = Game::new(87);
        g.pos = Vec3::Z * 8.;
        g.map.traps.clear();
        g.map.navigate(g.pos);
        g.barrels.clear();
        let mut audio = Audio::new(true);
        g.enemies = vec![Enemy::new(0, g.pos + Vec3::X)];
        audio.tick(Some(&g), 0., true);
        assert_eq!(audio.cues[0].stem, "foe00");
        g.enemies.clear();
        g.spawn(31, Vec3::ZERO);
        g.enemies[0].special = 0.;
        let mut windows = Vec::new();
        for t in 0..480 {
            g.events.clear();
            if t == 60 {
                g.events.push(Event::Shot {
                    muzzle: g.pos,
                    weapon: 0,
                    pistol: false,
                });
            }
            let prev = g.enemies[0].attack;
            g.time += DT;
            chase(&mut g, DT);
            if prev < 0.3 && g.enemies[0].attack >= 0.3 {
                windows.push(audio.frame);
            }
            audio.tick(Some(&g), 0., true);
        }
        let voices: Vec<_> = audio
            .cues
            .iter()
            .filter(|c| c.stem == "foe32")
            .map(|c| c.tick)
            .collect();
        assert_eq!(windows.len(), 2);
        assert_eq!(voices, windows);
        // The first window caught a gunshot. The second passed in silence.
        assert_eq!(audio.cues.iter().filter(|c| c.stem == "dash").count(), 1);
    }

    #[test]
    fn featured_hunters_keep_their_voice_and_spatial_attack_cues_separate() {
        let mut g = Game::new(1);
        for (kind, effect, stem, impact) in [
            (28, 32, "foe29", "land"),
            (29, 33, "foe30", "dash"),
            (30, 34, "foe31", "launch"),
            (32, 36, "foe33", "armor"),
            (33, 37, "foe34", "land"),
            (34, 38, "foe35", "launch"),
            (47, 52, "foe48", "attack48"),
            (48, 53, "foe49", "attack49"),
            (49, 54, "foe50", "attack50"),
            (50, 55, "foe51", "attack51"),
            (51, 56, "foe52", "attack52"),
            (52, 57, "foe53", "attack53"),
            (53, 58, "foe54", "attack54"),
            (54, 59, "foe55", "attack55"),
            (55, 60, "foe56", "attack56"),
            (56, 61, "foe57", "attack57"),
        ] {
            let mut audio = Audio::new(true);
            let pos = g.pos - Vec3::X * 15.;
            let target = g.pos + Vec3::X;
            g.enemies = vec![Enemy::new(0, target), Enemy::new(kind, pos)];
            g.enemies[1].attack = 0.1;
            g.events = vec![Event::Warning { kind: effect, pos }];
            audio.tick(Some(&g), 0., true);
            assert_eq!(audio.cues[0].stem, "warning");
            assert_eq!(audio.cues[1].stem, stem);
            assert!(audio.cues[1].pan < 0.);
            let (pulses, interval) = match kind {
                30 => (2, 60),
                32 => (3, 27),
                54 => (3, 21),
                56 => (3, 34),
                _ => (1, 60),
            };
            for _ in 0..pulses {
                g.events.clear();
                for _ in 1..interval {
                    audio.tick(Some(&g), 0., true);
                }
                g.events.push(Event::Blast {
                    kind: effect,
                    pos: target,
                });
                if kind == 28 || kind >= 47 {
                    g.events.push(Event::Hurt { from: pos });
                }
                audio.tick(Some(&g), 0., true);
                let cue = audio.cues.last().unwrap();
                assert_eq!(cue.tick, audio.frame - 1);
                assert_eq!(cue.stem, impact);
                assert!(cue.pan > 0.);
            }
            assert_eq!(audio.cues.iter().filter(|c| c.stem == stem).count(), 1);
        }
    }

    #[test]
    fn terminal_approach_leaves_room_for_hound_then_featured_encounter() {
        let mut g = Game::new(727);
        let mut audio = Audio::new(true);
        g.kiosks[0].progress = 1.;
        g.pos = g.kiosks[1].pos;
        g.enemies = vec![Enemy::new(20, g.pos + Vec3::X)];
        audio.tick(Some(&g), 0., true);
        assert!(audio.cues.is_empty());
        g.enemies[0].bound = true;
        for _ in 0..95 {
            audio.tick(Some(&g), 0., true);
        }
        g.enemies = vec![Enemy::new(26, g.pos - Vec3::X * 12.)];
        audio.tick(Some(&g), 0., true);
        assert_eq!(audio.cues.len(), 2);
        assert_eq!(audio.cues[0].stem, "foe28");
        assert_eq!(audio.cues[1].stem, "foe26");
    }

    #[test]
    fn a_rare_arrival_interrupts_a_pack_without_stacking_the_entire_cast() {
        let mut g = Game::new(1);
        let mut audio = Audio::new(true);
        g.enemies = vec![Enemy::new(0, g.pos + Vec3::X)];
        audio.tick(Some(&g), 1., true);
        for kind in [1, 9, 20, 25, 26, 27] {
            g.enemies.push(Enemy::new(kind, g.pos - Vec3::X * 8.));
        }
        g.enemies[4].pos.y += 6.;
        g.enemies[4].attack = 0.08;
        for _ in 0..600 {
            audio.tick(Some(&g), 1., true);
        }
        let calls = &audio.cues;
        assert_eq!(calls[0].stem, "foe00");
        assert_eq!(calls[1].stem, "foe25");
        assert_eq!(calls[2].stem, "foe26");
        assert_eq!(calls[3].stem, "foe27");
        assert!(calls[1].tick < 120 && calls[1].pan < 0.);
        for group in calls.windows(3) {
            let first = &group[0];
            assert!((group[2].tick - first.tick) as f32 * first.rate >= 210.);
            assert_ne!(group[0].stem, group[1].stem);
        }
    }

    #[test]
    fn windup_beats_idle_walkers_and_ignores_dead_or_distant_attackers() {
        let mut g = Game::new(1);
        let mut audio = Audio::new(true);
        g.enemies = vec![
            Enemy::new(0, g.pos - Vec3::X),
            Enemy::new(5, g.pos + Vec3::X * 14.),
            Enemy::new(25, g.pos + Vec3::Y * 30.),
            Enemy::new(27, g.pos - Vec3::X),
        ];
        g.enemies[1].attack = 0.12;
        g.enemies[3].hp = 0.;
        audio.tick(Some(&g), 1., true);
        assert_eq!(audio.cues[0].stem, "foe05");
        assert!(audio.cues[0].pan > 0.);
    }

    #[test]
    fn district_boss_reveals_play_even_beyond_proximity_range() {
        let mut g = Game::new(1);
        for id in 0..6 {
            let mut audio = Audio::new(true);
            let pos = g.pos + Vec3::X * 55.;
            g.map.id = id;
            g.phase = Phase::Boss;
            g.enemies = vec![Enemy::new(boss_kind(id), pos)];
            g.events = vec![Event::Boss { pos }];
            audio.tick(Some(&g), 1., true);
            g.events.clear();
            g.enemies[0].pos = g.pos + Vec3::X * 2.;
            for _ in 0..240 {
                audio.tick(Some(&g), 1., true);
            }
            assert_eq!(audio.cues.len(), 2);
            assert_eq!(audio.cues[1].stem, format!("foe{:02}", boss_kind(id)));
            assert!(audio.cues[1].pan > 0.);
        }
    }

    #[test]
    fn incident_cues_follow_the_map_and_leave_stride_intact() {
        let mut g = Game::new(1);
        let mut audio = Audio::new(true);
        g.events = vec![Event::District];
        for id in 0..6 {
            g.map.id = id;
            audio.tick(Some(&g), 0., false);
            assert_eq!(audio.cues.last().unwrap().stem, format!("incident{id}"));
        }
        g.events.clear();
        g.movement.plant = -1.;
        audio.tick(Some(&g), 0., false);
        assert_eq!(audio.cues.len(), 7);
        assert_eq!(audio.cues[6].stem, "land");
        assert!(audio.cues[6].pan < 0.);
    }

    #[test]
    fn district_scores_overlap_then_release_the_previous_loop() {
        let mut device = AudioManager::<MockBackend>::new(AudioManagerSettings {
            backend_settings: MockBackendSettings {
                sample_rate: 48_000,
            },
            internal_buffer_size: 480,
            ..Default::default()
        })
        .unwrap();
        let mut music = Music::default();
        let advance = |device: &mut AudioManager<MockBackend>, blocks| {
            for _ in 0..blocks {
                device.backend_mut().on_start_processing();
                device.backend_mut().process();
            }
            device.main_track().num_sounds()
        };
        for id in 0..6 {
            music.select(Some(id));
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while music.pending.is_some() {
                assert!(std::time::Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(1));
                music.update(&mut device, 0.38);
            }
            assert_eq!(advance(&mut device, 75), if id == 0 { 1 } else { 2 });
            assert_eq!(advance(&mut device, 80), 1);
            music.select(Some(id));
            assert!(music.pending.is_none());
        }
        music.select(None);
        assert_eq!(advance(&mut device, 105), 0);
    }

    #[test]
    fn approaching_hound_moves_across_the_stereo_field() {
        let mut g = Game::new(7);
        g.enemies = vec![Enemy::new(20, g.pos - Vec3::X * 14.)];
        g.enemies[0].bound = true;
        g.enemies[0].gait.blend = 1.;
        let mut audio = Audio::new(true);
        audio.tick(Some(&g), 1., true);
        g.enemies[0].pos = g.pos + Vec3::X * 3.;
        for _ in 0..16 {
            audio.tick(Some(&g), 1., true);
        }
        let steps: Vec<_> = audio.cues.iter().filter(|c| c.stem == "land").collect();
        assert_eq!(steps.len(), 2);
        assert!(steps[0].pan < 0. && steps[1].pan > 0. && steps[1].gain > 3. * steps[0].gain);
    }
    #[test]
    fn threat_swells_and_recedes_without_stacking_cues() {
        let mut g = Game::new(1);
        g.events.clear();
        g.terror = 0.;
        let mut audio = Audio::new(true);
        let quiet = Beds::levels(&g, 0, &audio.next);
        g.terror = 1.;
        g.enemies = vec![Enemy::new(19, g.pos - Vec3::X * 4.)];
        let hunt = Beds::levels(&g, 0, &audio.next);
        assert!(hunt.dread > quiet.dread && hunt.music < quiet.music);
        for _ in 0..120 {
            audio.tick(Some(&g), 1., true);
        }
        assert_eq!(audio.cues.len(), 1);
        assert_eq!(audio.cues[0].stem, "foe19");
        assert!(audio.cues[0].pan < 0.);
        g.events.push(Event::Boss {
            pos: g.pos + Vec3::Z * 8.,
        });
        audio.tick(Some(&g), 1., true);
        assert_eq!(audio.cues.last().unwrap().stem, "foe02");
        assert!(Beds::levels(&g, 121, &audio.next).music < hunt.music);
        assert_eq!(Beds::levels(&g, 300, &audio.next).music, hunt.music);
    }

    #[test]
    fn automatic_fire_keeps_the_first_report_strongest() {
        let mut g = Game::new(1);
        g.events = vec![Event::Shot {
            muzzle: g.pos,
            pistol: false,
            weapon: 4,
        }];
        let mut audio = Audio::new(true);
        audio.tick(Some(&g), 1., false);
        audio.tick(Some(&g), 1., false);
        assert_eq!(audio.cues[0].stem, "smg");
        assert!(audio.cues[1].gain < audio.cues[0].gain);
    }

    #[test]
    fn capture_uses_simulation_time_and_one_accent_per_trigger() {
        let mut game = Game::new(1);
        game.events = vec![Event::Shot {
            muzzle: game.pos,
            pistol: false,
            weapon: 0,
        }];
        for kill in [true, false] {
            game.events.push(Event::Hit {
                pos: game.pos + Vec3::X * if kill { -3. } else { 3. },
                zone: 0,
                head: false,
                kill,
                damage: 32,
            });
        }
        let mut audio = Audio::new(true);
        for _ in 0..60 {
            audio.tick(None, 0., false);
        }
        audio.tick(Some(&game), 0., false);
        assert_eq!(audio.cues.len(), 2);
        assert_eq!(audio.cues[0].tick, 60);
        assert_eq!(audio.cues[0].stem, "shotgun");
        assert_eq!(audio.cues[1].stem, "splatter");
        assert!(audio.cues[1].pan < 0.);
    }

    #[test]
    fn nearby_threat_pans_to_listener_right_and_respects_cooldown() {
        let mut game = Game::new(1);
        game.yaw = std::f32::consts::FRAC_PI_2;
        game.enemies = vec![Enemy::new(0, game.pos + Vec3::Z * 2.)];
        let mut audio = Audio::new(true);
        for _ in 0..120 {
            audio.tick(Some(&game), 1., true);
        }
        assert_eq!(audio.cues.len(), 1);
        assert_eq!(audio.cues[0].stem, "foe00");
        assert!(audio.cues[0].pan > 0.);
    }

    #[test]
    fn overlapping_hazards_favor_the_nearest_in_three_dimensions() {
        let mut game = Game::new(1);
        let mut audio = Audio::new(true);
        game.events = vec![
            Event::Warning {
                pos: game.pos - Vec3::X + Vec3::Y * 20.,
                kind: 14,
            },
            Event::Warning {
                pos: game.pos + Vec3::X * 2.,
                kind: 8,
            },
        ];
        for _ in 0..30 {
            audio.tick(Some(&game), 1., false);
        }
        assert_eq!(audio.cues.len(), 1);
        assert_eq!(audio.cues[0].stem, "warning");
        assert!(audio.cues[0].pan > 0.);

        game.events = vec![
            Event::Blast {
                pos: game.pos - Vec3::X,
                kind: 15
            };
            10
        ];
        game.events.extend(
            [Event::Hit {
                pos: game.pos,
                zone: 5,
                head: false,
                kill: true,
                damage: 99,
            }; 150],
        );
        audio.tick(Some(&game), 1., false);
        assert_eq!(audio.cues.len(), 2);
        assert_eq!(audio.cues[1].stem, "boom");
        assert!(audio.cues[1].pan < 0.);
    }

    #[test]
    fn pad_supersedes_landing_and_armor_has_its_own_cue() {
        let mut game = Game::new(1);
        let mut audio = Audio::new(true);
        game.events = vec![
            Event::Land,
            Event::Pad,
            Event::Jump,
            Event::Hit {
                pos: game.pos,
                zone: 4,
                head: false,
                kill: false,
                damage: 1,
            },
        ];
        audio.tick(Some(&game), 1., false);
        let stems: Vec<_> = audio.cues.iter().map(|c| c.stem).collect();
        assert_eq!(stems, ["launch", "armor"]);
    }
}
