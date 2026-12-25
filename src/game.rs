//! Last Service. Advance with one Input per 1/60 s of gameplay.
//! Actor positions are at the feet, including on rooftops and in the air.
use crate::district::{District, NAMES};
use crate::motion::Motion;
use sapphire_math::{Pcg32, Vec2, Vec3, det};

pub const DT: f32 = 1.0 / 60.0;
pub const EXIT: Vec3 = Vec3::new(0., 0., -17.);
pub(crate) const KIND_COUNT: usize = 57;
// Base HP, metres/second, horizontal collision radius, rig (walk, run, brute).
const ARCHETYPES: [(f32, f32, f32, usize); KIND_COUNT] = [
    (78., 2.15, 0.33, 0),   // walker
    (61., 4.70, 0.31, 1),   // runner
    (1540., 3.55, 0.63, 2), // brute
    (66., 4.25, 0.30, 1),   // spider
    (94., 3.75, 0.34, 1),   // leaper
    (96., 2.45, 0.35, 0),   // spitter
    (120., 2.60, 0.33, 0),  // screamer
    (155., 2.15, 0.44, 0),  // bulwark
    (90., 3.20, 0.39, 0),   // bloater
    (98., 5.20, 0.33, 1),   // reaper
    (140., 2.50, 0.37, 0),  // warden
    (122., 3.00, 0.34, 0),  // medic
    (215., 3.35, 0.46, 0),  // crusher
    (86., 3.90, 0.33, 0),   // ghost
    (1740., 4.1, 0.65, 2),
    (1380., 5.2, 0.61, 2),
    (1520., 3.8, 0.63, 2),
    (1850., 4.6, 0.66, 2),
    (1620., 5., 0.63, 2),
    (116., 6.8, 0.34, 1),
    (136., 6.3, 0.34, 1),
    (130., 5.1, 0.37, 0),
    (470., 4.4, 0.6, 2),
    (390., 3.3, 0.6, 2),
    (420., 3.9, 0.6, 2),
    (850., 4.9, 0.65, 2),
    (235., 4.25, 0.5, 1),
    (485., 4.55, 0.57, 0),
    (295., 4.8, 0.54, 2),  // Hart
    (380., 3.25, 0.67, 2), // Lure
    (320., 3.6, 0.49, 2),  // Choir
    (205., 3.9, 0.43, 0),  // Hush
    (315., 4.55, 0.53, 2), // Medusa
    (203., 5.29, 0.44, 1), // Crooked
    (545., 3.65, 0.61, 2), // Rat King
    (242., 4.65, 0.45, 1), // Vesper
    (472., 2.25, 0.81, 2), // Ossuary
    (235., 6.55, 0.44, 1), // Muzzle
    (418., 3.65, 0.78, 2), // Bisque
    (261., 4.82, 0.51, 0), // Auntie
    (399., 3.22, 0.73, 2), // Brood
    (405., 3.59, 0.74, 2), // Tenant
    (342., 3.13, 0.74, 2), // Pall
    (225., 5.24, 0.4, 1),  // Pelt
    (232., 4.98, 0.57, 1), // Skim
    (427., 3.24, 0.85, 2), // Knell
    (284., 4.27, 0.42, 0), // Slicker
    (307., 3.40, 0.46, 0), // Porter
    (281., 5.10, 0.71, 1), // Baggage
    (372., 4.60, 0.66, 2), // Brocade
    (238., 3.80, 0.46, 0), // Voyeur
    (253., 3.65, 0.40, 0), // Linen
    (363., 3.60, 0.60, 2), // Drain
    (416., 3.20, 0.78, 2), // Lullaby
    (278., 3.50, 0.47, 0), // Operator
    (379., 3.35, 0.65, 2), // Threshold
    (432., 3.30, 0.76, 2), // Heir
];

// District hunters use the same landmark for sight lines and hit tests.
// Local right, height and forward in metres, then ellipsoid radii.
const HUNTER_HEADS: [([f32; 3], [f32; 3]); KIND_COUNT - 35] = [
    ([0., 1.28, 0.26], [0.20, 0.23, 0.25]),
    ([0., 0.90, 1.10], [0.54, 0.43, 0.47]),
    ([0., 1.15, 1.16], [0.26, 0.33, 0.35]),
    ([0., 0.92, 1.00], [0.52, 0.58, 0.32]),
    ([0., 1.73, 0.79], [0.275, 0.32, 0.28]),
    ([0., 0.79, 0.87], [0.53, 0.57, 0.31]),
    ([0., 0.84, 1.07], [0.48, 0.44, 0.44]),
    ([0., 0.35, 1.00], [0.45, 0.30, 0.26]),
    ([0., 1.45, 0.28], [0.21, 0.27, 0.19]),
    ([0., 0.34, 0.66], [0.64, 0.26, 0.38]),
    ([0., 0.88, 0.64], [0.42, 0.32, 0.40]),
    ([0.56, 1.93, 0.30], [0.25, 0.29, 0.24]),
    ([0., 2.16, 0.49], [0.19, 0.21, 0.19]),    // Porter
    ([0., 0.72, 0.49], [0.34, 0.16, 0.18]),    // Baggage
    ([0., 0.54, 0.76], [0.54, 0.32, 0.33]),    // Brocade
    ([0., 1.55, 0.43], [0.22, 0.25, 0.23]),    // Voyeur
    ([0., 1.58, 0.54], [0.21, 0.26, 0.19]),    // Linen
    ([0., 0.94, 0.68], [0.34, 0.33, 0.25]),    // Drain
    ([0., 1.04, 0.71], [0.42, 0.34, 0.31]),    // Lullaby
    ([0., 2.02, 0.08], [0.20, 0.25, 0.21]),    // Operator
    ([-0.36, 1.76, 0.18], [0.24, 0.18, 0.19]), // Threshold
    ([0., 1.51, 0.31], [0.20, 0.25, 0.21]),    // Heir
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// +X right, +Y forward. Length capped at 1.
    pub movement: Vec2,
    /// Radians this tick, +X right, +Y up.
    pub look: Vec2,
    pub fire: bool,
    pub aim: bool,
    pub jump: bool,
    /// One tick presses, remaining buttons above held.
    pub dash: bool,
    pub reload: bool,
    pub swap: bool,
    pub select: u8,
    pub burst: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Power,
    Boss,
    Exit,
    Upgrade,
    Dead,
}

/// Read immediately after tick. One Shot per trigger, one Impact per pellet.
/// Damage feedback is coalesced into one Hit per enemy per trigger.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Haunt {
        pos: Vec3,
        cue: u8,
    },
    District,
    Shot {
        muzzle: Vec3,
        weapon: u8,
        pistol: bool,
    },
    Impact {
        pos: Vec3,
        blood: bool,
    },
    Hit {
        pos: Vec3,
        zone: u8,
        head: bool,
        kill: bool,
        damage: u32,
    },
    Shell,
    Swap,
    Dash,
    Jump,
    Land,
    Climb,
    Pad,
    Warning {
        pos: Vec3,
        kind: u8,
    },
    Blast {
        pos: Vec3,
        kind: u8,
    },
    Perfect,
    Discharge,
    Hurt {
        from: Vec3,
    },
    Pickup {
        pos: Vec3,
        health: bool,
    },
    Power {
        pos: Vec3,
    },
    Boss {
        pos: Vec3,
    },
    Exit,
    Clear,
    Death,
}

#[derive(Clone, Copy, Debug)]
pub struct Enemy {
    pub train: [Vec3; 10],
    pub bound: bool,
    pub id: u32,
    /// Index into the enemy archetype table below.
    pub kind: u8,
    pub pos: Vec3,
    pub yaw: f32,
    pub stride: f32,
    pub gait: crate::gait::Locomotion,
    /// 0 resting, up to 0.7 windup, then strike.
    pub attack: f32,
    /// 1 at impact, 0 at rest.
    pub hurt: f32,
    /// Seconds since death. Zero while alive.
    pub dead: f32,
    pub ragdoll: crate::ragdoll::Body,
    pub hp: f32,
    pub max_hp: f32,
    pub cooldown: f32,
    pub push: Vec3,
    pub heading: Vec3,
    pub speed: f32,
    pub vy: f32,
    pub special: f32,
    pub climb: f32,
    pub target: Vec3,
    pub casting: bool,
    /// Seconds remaining on a leg wound.
    pub limp: f32,
    pub stage: u8,
    pub aim: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct Hazard {
    pub pos: Vec3,
    pub radius: f32,
    /// Remaining lifetime and initial duration, in seconds.
    pub life: f32,
    pub ttl: f32,
    pub kind: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct Kiosk {
    pub pos: Vec3,
    /// Hold position nearby to charge. 1 = powered.
    pub progress: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Pickup {
    pub pos: Vec3,
    /// true = first aid, false = shells.
    pub health: bool,
    pub life: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Upgrade {
    pub name: &'static str,
    pub desc: &'static str,
    pub id: u8,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub first_person: bool,
    pub roamer: bool,
    pub first_contact: bool,
    pub featured: bool,
    pub armory: crate::armory::Armory,
    pub intercept: crate::intercept::Intercept,
    pub dispatch: crate::dispatch::Dispatch,
    pub haunt: crate::haunt::Haunt,
    pub story: crate::story::Story,
    pub locked: f32,
    pub wanted: u8,
    pub bounty: crate::bounty::Bounty,
    pub seed: u64,
    pub phase: Phase,
    pub time: f32,
    pub elapsed: f32,
    pub threat: f32,
    pub map: District,
    pub movement: Motion,
    pub hazards: Vec<Hazard>,
    pub barrels: Vec<Vec3>,
    pub itinerary: [u8; 6],
    pub night: u32,
    pub score: u32,
    pub kills: u32,
    pub combo: u32,
    pub combo_time: f32,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub speed: f32,
    pub stride: f32,
    pub hp: f32,
    pub max_hp: f32,
    /// Normalized effects. dash, hit, hurt and recoil decay from 1.
    pub aim: f32,
    pub dash: f32,
    pub hurt: f32,
    pub recoil: f32,
    pub hit: f32,
    /// 0 body, 1 legs, 2 head, 3 exposed weak point, 4 armor, 5 blast.
    pub hit_zone: u8,
    pub challenge: u32,
    pub challenge_notice: f32,
    pub headshot: bool,
    /// Seconds until ready; slow is remaining perfect dodge time.
    pub dash_cd: f32,
    pub slow: f32,
    /// Lullaby's pulse weakens running speed, fading to zero over two seconds.
    pub drowsy: f32,
    /// 0 idle, otherwise progress to the next shell, 0 to 1.
    pub reload: f32,
    pub pistol: bool,
    pub gun: u8,
    pub clips: [u32; 4],
    pub stocks: [u32; 4],
    pub terror: f32,
    /// Shotgun only. Pistol has unlimited ammo.
    pub ammo: u32,
    pub reserve: u32,
    pub capacity: u32,
    pub enemies: Vec<Enemy>,
    pub pickups: Vec<Pickup>,
    pub incident: crate::incidents::Incident,
    pub defense: Option<crate::defense::Defense>,
    pub kiosks: [Kiosk; 3],
    pub events: Vec<Event>,
    pub choices: [Upgrade; 3],
    pub rng: Pcg32,
    pub loot_rng: Pcg32,
    pub shot_rng: Pcg32,
    pub dash_dir: Vec3,
    pub invulnerable: f32,
    pub fire_cd: f32,
    pub spawn_cd: f32,
    pub damage: f32,
    pub dash_delay: f32,
    pub reload_delay: f32,
    pub fire_rate: f32,
    pub leech: f32,
    pub blood_lily: bool,
    pub refund: bool,
    pub blast_dash: bool,
    pub wave: u32,
    pub horde: bool,
    pub variant: u32,
    pub charge: u32,
    pub burst_radius: f32,
    pub precision: f32,
    pub salvage: bool,
    pub buffer: f32,
    pub fire_held: bool,
    drawing: bool,
}

pub(crate) fn ground(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 0., z)
}
pub(crate) fn front(yaw: f32) -> Vec3 {
    ground(det::sin(yaw), -det::cos(yaw))
}
fn right(yaw: f32) -> Vec3 {
    ground(det::cos(yaw), det::sin(yaw))
}
fn decay(t: &mut f32, dt: f32) {
    *t = (*t - dt).max(0.);
}

const PERKS: [Upgrade; 12] = [
    Upgrade {
        name: "BUCKSHOT",
        desc: "+25% DAMAGE",
        id: 0,
    },
    Upgrade {
        name: "LONG TUBE",
        desc: "+2 SHELL CAPACITY",
        id: 1,
    },
    Upgrade {
        name: "QUICK HANDS",
        desc: "25% LESS RELOAD TIME",
        id: 2,
    },
    Upgrade {
        name: "IRON HEART",
        desc: "+30 MAX HP AND FULL HEAL",
        id: 3,
    },
    Upgrade {
        name: "AFTERIMAGE",
        desc: "25% SHORTER DASH COOLDOWN",
        id: 4,
    },
    Upgrade {
        name: "BLOOD LILY",
        desc: "+3 HP HEAD / CORE. 30 PER NIGHT",
        id: 5,
    },
    Upgrade {
        name: "HAIR TRIGGER",
        desc: "+20% FIRE RATE",
        id: 6,
    },
    Upgrade {
        name: "DEAD EYE",
        desc: "HEAD KILL LOADS SHELL. 8 PER NIGHT",
        id: 7,
    },
    Upgrade {
        name: "SHOCK WAVE",
        desc: "DASH TO REPEL ENEMIES",
        id: 8,
    },
    Upgrade {
        name: "AMPLIFIER",
        desc: "+2M DISCHARGE RADIUS",
        id: 9,
    },
    Upgrade {
        name: "SHARPSHOOTER",
        desc: "+35% HEAD AND CORE DAMAGE",
        id: 10,
    },
    Upgrade {
        name: "SALVAGE",
        desc: "AMMO ALSO ADDS 20 CHARGE",
        id: 11,
    },
];

pub fn boss_name(kind: u8) -> &'static str {
    match kind {
        14 => "UNDERTOW",
        15 => "THE WIDOW",
        16 => "THE DIRECTOR",
        17 => "FURNACE",
        18 => "RINGMASTER",
        22 => "RAM",
        23 => "MATRON",
        24 => "BELLMAN",
        _ => "THE BRUTE",
    }
}
pub fn boss_kind(id: u8) -> u8 {
    [2, 14, 15, 16, 17, 18][id as usize]
}
impl Enemy {
    pub fn is_boss(&self) -> bool {
        matches!(self.kind, 2 | 14..=18)
    }
    pub fn is_elite(&self) -> bool {
        matches!(self.kind, 22..=24)
    }
    pub fn new(kind: u8, pos: Vec3) -> Self {
        let hp = ARCHETYPES[kind as usize].0;
        Self {
            id: 0,
            train: [Vec3::ZERO; 10],
            bound: false,
            kind,
            pos,
            hp,
            max_hp: hp,
            yaw: 0.,
            stride: 0.,
            gait: crate::gait::Locomotion::default(),
            attack: 0.,
            hurt: 0.,
            dead: 0.,
            ragdoll: Default::default(),
            cooldown: 0.,
            push: Vec3::ZERO,
            heading: Vec3::NEG_Z,
            speed: 0.,
            vy: 0.,
            climb: 0.,
            casting: false,
            special: 1.,
            target: pos,
            limp: 0.,
            stage: 0,
            aim: pos,
        }
    }
    pub fn pace(&self) -> f32 {
        ARCHETYPES[self.kind as usize].1
    }
    pub(crate) fn radius(&self) -> f32 {
        ARCHETYPES[self.kind as usize].2
    }
    fn rig(&self) -> usize {
        ARCHETYPES[self.kind as usize].3
    }
    fn hunter_head(&self) -> ([f32; 3], [f32; 3]) {
        let (mut center, radii) = HUNTER_HEADS[(self.kind - 35) as usize];
        // Follow the large movements of the attack rig. Breathing and gait
        // stay within the resting radii, independent of render detail.
        let ramp = |start: f32, end: f32| {
            let t = ((self.attack - start) / (end - start)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        match self.kind {
            49 => {
                let wind = ramp(0., 0.50) * (1. - ramp(0.52, 0.69));
                let bite = ramp(0.49, 0.678) * (1. - ramp(0.73, 0.97));
                let close = ramp(0.673, 0.759) * (1. - ramp(0.8, 1.));
                center[1] += 0.076 * wind + 0.07 * bite - 0.11 * close;
                center[2] += -0.143 * wind + 0.226 * bite + 0.058 * close;
            }
            53 => {
                let impact = ramp(0.67, 0.755);
                let fold = (0.76 * ramp(0., 0.58) + 0.24 * ramp(0.56, 0.68)) * (1. - impact);
                let release = impact * (1. - ramp(0.75, 1.));
                center[1] += -0.19 * fold
                    + 0.094 * det::cos(self.attack * std::f32::consts::TAU * 4.) * release;
            }
            55 => {
                let wind = ramp(0., 0.46) * (1. - ramp(0.59, 0.7));
                let hide = ramp(0.435, 0.574) * (1. - ramp(0.833, 1.));
                center = (Vec3::from_array(center) + Vec3::new(0.038, 0.044, 0.137) * wind)
                    .lerp(Vec3::new(-0.157, 1.73, -0.372), hide)
                    .to_array();
            }
            _ => {}
        }
        (center, radii)
    }
    pub fn head_center(&self) -> Vec3 {
        let (height, forward) = match self.kind {
            28 => (2.36, 1.04),
            29 => (1., 0.42),
            30 => (3.06, 0.26),
            31 => (1.22, 0.61),
            32 => (1.86, 0.84),
            33 => (0.48, 0.86),
            34 => (1.94, 0.70),
            35.. => {
                let ([x, y, z], _) = self.hunter_head();
                let yaw = self.gait.facing.unwrap_or(self.yaw);
                return self.pos + front(yaw) * z + right(yaw) * x + Vec3::Y * y;
            }
            _ => (
                [1.58, 1.34, 2.59][self.rig()],
                [0.16, 0.44, 0.46][self.rig()],
            ),
        };
        self.pos + front(self.yaw) * forward + Vec3::Y * height
    }
}

impl Game {
    pub fn new(seed: u64) -> Self {
        Self::at(seed, 0, false)
    }
    pub fn horde(seed: u64) -> Self {
        Self::at(seed, 0, true)
    }
    pub fn at(seed: u64, id: u8, horde: bool) -> Self {
        let id = id % NAMES.len() as u8;
        let mut itinerary = [0, 1, 2, 3, 4, 5];
        itinerary.swap(0, id as usize);
        let mut order = Pcg32::new(seed, 4);
        for i in (2..6).rev() {
            itinerary.swap(i, 1 + order.below(i as u32) as usize)
        }
        let mut g = Self {
            first_person: false,
            roamer: false,
            first_contact: false,
            featured: false,
            armory: Default::default(),
            story: Default::default(),
            intercept: Default::default(),
            dispatch: Default::default(),
            haunt: Default::default(),
            locked: 0.,
            wanted: 0,
            bounty: Default::default(),
            seed,
            itinerary,
            map: District::new(seed, id),
            movement: Motion::default(),
            hazards: Vec::new(),
            barrels: Vec::new(),
            elapsed: 0.,
            threat: 1.,
            hit_zone: 0,
            challenge: 0,
            challenge_notice: 0.,
            burst_radius: 8.,
            precision: 1.,
            salvage: false,
            buffer: 0.,
            fire_held: false,
            drawing: false,
            phase: Phase::Power,
            time: 0.,
            night: 1,
            score: 0,
            kills: 0,
            combo: 0,
            combo_time: 0.,
            pos: ground(0., 10.),
            yaw: 0.,
            pitch: 0.,
            speed: 0.,
            stride: 0.,
            hp: 100.,
            max_hp: 100.,
            aim: 0.,
            dash: 0.,
            hurt: 0.,
            recoil: 0.,
            hit: 0.,
            headshot: false,
            dash_cd: 0.,
            slow: 0.,
            drowsy: 0.,
            reload: 0.,
            pistol: false,
            gun: 0,
            clips: [0; 4],
            stocks: [0; 4],
            terror: 0.,
            ammo: 6,
            reserve: 18,
            capacity: 6,
            enemies: Vec::with_capacity(80),
            pickups: vec![],
            incident: Default::default(),
            defense: None,
            kiosks: [Kiosk {
                pos: Vec3::ZERO,
                progress: 0.,
            }; 3],
            events: Vec::with_capacity(32),
            choices: [PERKS[0], PERKS[1], PERKS[2]],
            rng: Pcg32::new(seed, 1),
            loot_rng: Pcg32::new(seed, 2),
            shot_rng: Pcg32::new(seed, 3),
            dash_dir: Vec3::ZERO,
            invulnerable: 0.,
            fire_cd: 0.,
            spawn_cd: 0.,
            damage: 1.,
            dash_delay: 1.55,
            reload_delay: 0.39,
            fire_rate: 1.,
            leech: 0.,
            blood_lily: false,
            refund: horde,
            blast_dash: horde,
            wave: 0,
            horde,
            variant: 0,
            charge: 0,
        };
        g.begin_night();
        g
    }
    fn open_horde(&mut self) {
        // Leave the flanks open for an escape. Stagger the second rank so
        // runners can break through the slow front line.
        self.enemies.clear();
        self.charge = 100;
        self.spawn_cd = 3.6;
        for row in 0..3 {
            for col in -3..=3 {
                let jitter = self.rng.unit_f32() * 0.65;
                let stagger = if row == 1 { -0.63 } else { 0. };
                let p = ground(
                    0.62 + col as f32 * 1.42 + stagger,
                    2.6 - row as f32 * 1.94 - jitter,
                );
                let runner = row > 0 && self.rng.below(3) == 0;
                self.spawn(u8::from(runner), p);
            }
        }
    }
    pub fn camera(&self) -> Vec3 {
        if self.first_person {
            // The sight ray and the rendered eye share the exact same origin.
            let stride = self.movement.sprint * (1. - self.aim) * (1. - self.movement.flight);
            let bob = if self.haunt.reduced {
                0.
            } else {
                0.019 * stride * (self.stride * 2.).sin() - 0.045 * self.movement.landing
            };
            self.pos + Vec3::Y * (1.6 + bob)
        } else {
            crate::motion::camera(self)
        }
    }
    pub fn forward(&self) -> Vec3 {
        front(self.yaw) * det::cos(self.pitch) + Vec3::Y * det::sin(self.pitch)
    }
    pub fn muzzle(&self) -> Vec3 {
        if self.first_person {
            let side = right(self.yaw);
            return self.camera()
                + self.forward() * (if self.pistol { 0.49 } else { 0.71 })
                + side * (0.16 * (1. - self.aim))
                - side.cross(self.forward()) * (0.15 - 0.10 * self.aim);
        }
        self.pos
            + Vec3::Y * 1.33
            + right(self.yaw) * 0.32
            + self.forward() * if self.pistol { 0.64 } else { 0.96 }
    }
    pub fn powered(&self) -> usize {
        self.kiosks.iter().filter(|k| k.progress >= 1.).count()
    }
    pub fn boss(&self) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.is_boss() && e.dead == 0.)
    }
    pub fn objective(&self) -> &'static str {
        match self.phase {
            Phase::Power => "POWER THE STATION",
            Phase::Boss => "HUNT THE BOSS",
            Phase::Exit => "REACH THE STATION",
            Phase::Upgrade => "CHOOSE AN UPGRADE",
            Phase::Dead => "SERVICE ENDED",
        }
    }
    pub fn target(&self) -> Vec3 {
        if let Some(pos) = crate::dispatch::target(self) {
            return pos;
        }
        if let Some(d) = self.defense {
            return self.kiosks[d.site].pos;
        }
        match self.phase {
            Phase::Power => self
                .kiosks
                .iter()
                .filter(|k| k.progress < 1.)
                .min_by(|a, b| {
                    self.pos
                        .distance_squared(a.pos)
                        .total_cmp(&self.pos.distance_squared(b.pos))
                })
                .map_or(EXIT, |k| k.pos),
            Phase::Boss => self.boss().map_or(EXIT, |e| e.pos),
            _ => EXIT,
        }
    }
    /// Between nights. Index is zero based. Preserve all upgrades and score.
    pub fn choose(&mut self, index: usize) {
        if self.phase != Phase::Upgrade || index >= 3 {
            return;
        }
        match self.choices[index].id {
            0 => self.damage *= 1.25,
            1 => self.capacity += 2,
            2 => self.reload_delay *= 0.75,
            3 => {
                self.max_hp += 30.;
                self.hp = self.max_hp
            }
            4 => self.dash_delay *= 0.75,
            5 => self.blood_lily = true,
            6 => self.fire_rate *= 1.2,
            7 => self.refund = true,
            8 => self.blast_dash = true,
            9 => self.burst_radius += 2.,
            10 => self.precision *= 1.35,
            11 => self.salvage = true,
            _ => unreachable!(),
        }
        self.night += 1;
        let slot = (self.night as usize - 1) % self.itinerary.len();
        if slot == 0 {
            // Each circuit visits every district once. Avoid doubling back
            // through the same district on either side of the boundary.
            let mut order = Pcg32::new(self.seed, 4 + u64::from(self.night));
            for i in (1..self.itinerary.len()).rev() {
                self.itinerary.swap(i, order.below(i as u32 + 1) as usize);
            }
            if self.itinerary[0] == self.map.id {
                self.itinerary.swap(0, 1);
            }
        }
        let id = self.itinerary[slot];
        let seed = self
            .seed
            .wrapping_add(0x9e3779b97f4a7c15u64.wrapping_mul(self.night as u64 - 1));
        self.map = District::new(seed, id);
        self.hp = (self.hp + 35.).min(self.max_hp);
        self.ammo = self.capacity;
        self.reserve = self.reserve.max(18);
        self.clips = std::array::from_fn(|i| {
            if self.armory.owned[i + 2] {
                [24, 6, 34, 5][i]
            } else {
                0
            }
        });
        self.begin_night();
    }

    fn begin_night(&mut self) {
        self.phase = Phase::Power;
        self.time = 0.;
        self.buffer = 0.;
        self.fire_held = false;
        self.drawing = false;
        self.threat = self.difficulty();
        self.movement = Motion::default();
        self.hazards.clear();
        self.barrels = self.map.drums.clone();
        self.hit_zone = 0;
        self.challenge = 0;
        self.challenge_notice = 6.;
        self.enemies.clear();
        self.pickups.clear();
        self.events.clear();
        self.pos = ground(0., 10.);
        self.yaw = 0.;
        self.pitch = 0.;
        self.stride = 0.;
        self.speed = 0.;
        self.fire_cd = 0.;
        self.pistol = false;
        self.gun = 0;
        self.terror = 0.;
        self.hit = 0.;
        self.headshot = false;
        self.aim = 0.;
        self.recoil = 0.;
        self.reload = 0.;
        self.invulnerable = 0.;
        self.dash_cd = 0.;
        self.dash = 0.;
        self.hurt = 0.;
        self.slow = 0.;
        self.drowsy = 0.;
        self.combo = 0;
        self.combo_time = 0.;
        self.wave = 0;
        self.spawn_cd = 3.2;
        self.incident = Default::default();
        self.roamer = false;
        self.first_contact = false;
        self.featured = false;
        self.locked = 0.;
        self.bounty = Default::default();
        crate::armory::place(self);
        self.intercept = Default::default();
        crate::dispatch::reset(self);
        crate::haunt::reset(self);
        crate::story::reset(self);
        self.defense = None;
        self.kiosks = self.map.sites.map(|pos| Kiosk { pos, progress: 0. });
        for (i, &pos) in self.map.loot.iter().enumerate() {
            let health = (i + self.map.id as usize).is_multiple_of(3);
            self.pickups.push(Pickup {
                pos,
                health,
                life: f32::INFINITY,
            });
        }
        self.variant = if self.night == 1 {
            0
        } else {
            (self.variant + 1 + self.rng.below(2)) % 3
        };
        // The plaza teaches a different threat before the first long wave.
        // Use a separate seed bit to change the rear rank without shifting
        // the RNG stream that controls loot and later waves.
        let alt = self
            .map
            .seed
            .rotate_left(11)
            .wrapping_mul(0x9e3779b97f4a7c15)
            >> 63
            != 0;
        let (point, rank, depth) = match self.map.id {
            1 => (1, [0, 1, 5, 0, if alt { 3 } else { 4 }, 0], -1.8), // crossing rush
            2 => (0, [3, 0, 13, if alt { 4 } else { 3 }, 0, 0], -3.2), // watch the apparition
            3 => (11, [0, 0, 1, 0, 1, if alt { 5 } else { 6 }], -0.8), // separate the medic
            4 => (0, [7, 0, if alt { 12 } else { 8 }, 0, 1, 0], -1.5), // shoot around the shield
            5 => (1, [0, 3, if alt { 6 } else { 4 }, 1, 0, 0], 1.4),  // split the two flanks
            _ => (0, [0, 0, 1, 0, 1, 3], 0.),
        };
        self.spawn(point, ground(0.62, 2.6 + depth));
        let flank = if self.rng.below(2) == 0 { -1. } else { 1. };
        let spread = self.rng.unit_f32() * 1.4;
        for (kind, pos) in rank.into_iter().zip([
            ground((-3.1 - spread) * flank, -1.7 - depth),
            ground((4.4 - spread) * flank, -4.5 - depth),
            ground(-2. * flank, -14.),
            ground(-10., -4.),
            ground(11., -6.),
            ground(3., -16.),
        ]) {
            self.spawn(kind, pos);
        }
        if self.horde {
            self.open_horde()
        } else if self.night > 1 {
            self.wave_spawn()
        }
    }
    // Bodies remain in the actor list while they settle and wither.
    pub(crate) fn at_enemy_cap(&self, limit: usize) -> bool {
        self.enemies.len() >= limit && self.enemies.iter().filter(|e| e.dead == 0.).count() >= limit
    }
    pub(crate) fn spawn(&mut self, kind: u8, pos: Vec3) {
        // Keep one slot open for the boss even if a screamer summons more
        // infected on the exact frame the third kiosk finishes charging.
        if self.phase == Phase::Power && !matches!(kind, 2 | 14..=18) && self.at_enemy_cap(64) {
            return;
        }
        let mut e = Enemy::new(kind, pos);
        e.id = self.rng.next_u32();
        e.stride = self.rng.unit_f32() * std::f32::consts::TAU;
        e.yaw = det::atan2(self.pos.x - pos.x, pos.z - self.pos.z);
        e.heading = front(e.yaw);
        e.special = 0.8 + 2. * self.rng.unit_f32();
        e.max_hp *= 1. + (self.threat - 1.) * if e.is_boss() { 0.15 } else { 0.12 };
        if e.is_boss() {
            e.max_hp *= 1.26;
            e.special = 0.35;
        }
        e.hp = e.max_hp;
        self.enemies.push(e);
    }

    pub fn tick(&mut self, input: Input) {
        self.events.clear();
        if matches!(self.phase, Phase::Dead | Phase::Upgrade) {
            return;
        }
        self.time += DT;
        self.elapsed += DT;
        self.threat = self.difficulty();
        decay(&mut self.combo_time, DT);
        if self.combo_time == 0. {
            self.combo = 0
        }
        decay(&mut self.hurt, DT * 2.);
        decay(&mut self.recoil, DT * 5.);
        decay(&mut self.hit, DT * 4.);
        decay(&mut self.slow, DT);
        decay(&mut self.drowsy, DT * 0.5);
        decay(&mut self.invulnerable, DT);
        decay(&mut self.dash_cd, DT);
        decay(&mut self.dash, DT / 0.24);
        decay(&mut self.fire_cd, DT);
        self.yaw = det::wrap_angle(self.yaw + input.look.x);
        self.pitch = (self.pitch + input.look.y).clamp(-1.05, 0.82);
        self.aim += ((input.aim as u8 as f32) - self.aim).clamp(-DT * 8., DT * 8.);
        crate::motion::tick(self, &input);
        if input.burst && self.charge >= 100 {
            self.discharge();
        }
        self.weapon(input);
        crate::incidents::tick(self);
        let dt = if self.slow > 0. { DT * 0.25 } else { DT };
        self.map.navigate(self.pos);
        crate::horde::chase(self, dt);
        let mut dread = (0.42 - self.hp / self.max_hp).clamp(0., 0.42);
        for e in &self.enemies {
            if e.dead > 0. {
                continue;
            }
            let dir = e.pos - self.pos;
            let behind = dir.dot(front(self.yaw)) < 0.;
            let force = if e.is_boss() || matches!(e.kind, 19..=21 | 25..) {
                1.3
            } else if e.is_elite() {
                1.05
            } else if behind {
                0.36
            } else {
                0.16
            };
            dread = dread.max((1. - dir.length() / (if force > 1. { 26. } else { 6. })) * force);
        }
        // A district-wide power drop leaves the player with the shoulder lamp.
        let blackout = (self.time + 5.1 * self.map.id as f32) % 36.;
        dread = dread.max(((2.9 - (blackout - 23.).abs()) * 1.7).clamp(0., 0.91));
        self.terror += (dread.min(1.) - self.terror).clamp(-DT * 0.47, DT * 2.8);
        if self.hp <= 0. {
            self.phase = Phase::Dead;
            self.events.push(Event::Death);
            return;
        }
        self.collect();
        crate::armory::collect(self);
        decay(&mut self.locked, DT);
        decay(&mut self.bounty.notice, DT);
        crate::intercept::tick(self);
        crate::dispatch::tick(self);
        self.objectives();
        self.check_challenge();
        crate::story::tick(self);
        self.spawn_cd -= DT;
        if self.spawn_cd <= 0. && self.phase != Phase::Upgrade {
            self.wave_spawn()
        }
        crate::haunt::tick(self);
    }

    pub fn bonus(&self) -> (&'static str, u32, &'static str) {
        match self.map.id {
            0 => ("HEADSHOT KILLS", 8, "+20% CRITICAL DAMAGE"),
            1 => ("AIRBORNE GUN KILLS", 3, "FASTER DODGE RECOVERY"),
            2 => ("PERFECT DODGES", 2, "+1 HP PER KILL"),
            3 => ("LEG HITS", 6, "+20 MAX HP"),
            4 => ("BLAST KILLS", 6, "+1 M DISCHARGE RANGE"),
            _ => ("KILL COMBO", 8, "+15% FIRE RATE"),
        }
    }
    fn check_challenge(&mut self) {
        decay(&mut self.challenge_notice, DT);
        let (_, goal, _) = self.bonus();
        if self.challenge >= goal {
            return;
        }
        let now = match self.map.id {
            5 => self.combo.max(self.challenge),
            id => {
                self.challenge
                    + self
                        .events
                        .iter()
                        .filter(|e| match (id, e) {
                            (
                                0,
                                Event::Hit {
                                    zone: 2,
                                    kill: true,
                                    ..
                                },
                            ) => true,
                            (
                                1,
                                Event::Hit {
                                    zone: 0..=4,
                                    kill: true,
                                    ..
                                },
                            ) => !self.movement.grounded,
                            (2, Event::Perfect) | (3, Event::Hit { zone: 1, .. }) => true,
                            (
                                4,
                                Event::Hit {
                                    zone: 5,
                                    kill: true,
                                    ..
                                },
                            ) => true,
                            _ => false,
                        })
                        .count() as u32
            }
        }
        .min(goal);
        if now == self.challenge {
            return;
        }
        self.challenge = now;
        self.challenge_notice = 2.5;
        if now == goal {
            self.challenge_notice = 5.;
            match self.map.id {
                0 => self.precision *= 1.2,
                1 => self.dash_delay = (self.dash_delay * 0.8).max(0.33),
                2 => self.leech += 1.,
                3 => {
                    self.max_hp += 20.;
                    self.hp += 20.;
                }
                4 => self.burst_radius += 1.,
                _ => self.fire_rate *= 1.15,
            }
            self.score = self.score.saturating_add(1500);
            self.events.push(Event::Pickup {
                pos: self.pos,
                health: false,
            });
        }
    }
    fn collect(&mut self) {
        self.pickups.retain_mut(|p| {
            p.life -= DT;
            if self.pos.distance(p.pos) < 1.4 && (!p.health || self.hp < self.max_hp) {
                if p.health {
                    self.hp = (self.hp + 28.).min(self.max_hp)
                } else {
                    self.reserve = (self.reserve + 6).min(36);
                    for (j, (stock, n)) in self.stocks.iter_mut().zip([12, 3, 17, 2]).enumerate() {
                        if self.armory.owned[j + 2] {
                            *stock = (*stock + n).min([72, 18, 102, 15][j]);
                        }
                    }
                    if self.salvage {
                        self.charge = (self.charge + 20).min(100)
                    }
                }
                self.events.push(Event::Pickup {
                    pos: p.pos,
                    health: p.health,
                });
                return false;
            }
            p.life > 0.
        })
    }

    fn objectives(&mut self) {
        match self.phase {
            Phase::Power => {
                crate::defense::tick(self);
                let mut pulse = None;
                for (i, k) in self.kiosks.iter_mut().enumerate() {
                    if let Some(d) = self.defense
                        && (d.site != i || d.remaining > 0)
                    {
                        continue;
                    }
                    if k.progress >= 1. || k.pos.distance(self.pos) > 2.35 {
                        continue;
                    }
                    k.progress = (k.progress + DT / 1.45).min(1.);
                    if k.progress == 1. {
                        self.defense = None;
                        self.score = self.score.saturating_add(500);
                        self.reserve = (self.reserve + 3).min(36);
                        for (j, (stock, n)) in self.stocks.iter_mut().zip([6, 1, 9, 1]).enumerate()
                        {
                            if self.armory.owned[j + 2] {
                                *stock = (*stock + n).min([72, 18, 102, 15][j]);
                            }
                        }
                        self.charge = (self.charge + 25).min(100);
                        self.events.push(Event::Power { pos: k.pos });
                        pulse = Some(k.pos);
                    }
                }
                if let Some(pos) = pulse {
                    self.spawn_cd = self.spawn_cd.max(3.2);
                    self.repel(pos, 6.);
                    self.featured_encounter();
                }
                if self.powered() == 3 {
                    self.phase = Phase::Boss;
                    let pos = if self.pos.distance(EXIT) < 9. {
                        ground(0., -1.)
                    } else {
                        EXIT
                    };
                    self.spawn(boss_kind(self.map.id), pos);
                    self.events.push(Event::Boss { pos });
                    self.spawn_cd = 1.2;
                }
            }
            Phase::Boss if self.boss().is_none() => {
                self.phase = Phase::Exit;
                self.events.push(Event::Exit);
            }
            Phase::Exit if self.pos.distance(EXIT) < 2.45 => {
                self.phase = Phase::Upgrade;
                self.score = self
                    .score
                    .saturating_add(1000u32.saturating_mul(self.night));
                self.events.push(Event::Clear);
                let mut pool = PERKS.to_vec();
                pool.retain(|perk| match perk.id {
                    1 => self.capacity < 16,
                    2 => self.reload_delay > 0.12,
                    4 => self.dash_delay > 0.55,
                    5 => !self.blood_lily,
                    6 => self.fire_rate < 3.,
                    7 => !self.refund,
                    8 => !self.blast_dash,
                    9 => self.burst_radius < 14.,
                    11 => !self.salvage,
                    _ => true,
                });
                for choice in &mut self.choices {
                    *choice = pool.swap_remove(self.rng.below(pool.len() as u32) as usize);
                }
            }
            _ => {}
        }
    }

    pub(crate) fn repel(&mut self, center: Vec3, radius: f32) {
        for e in &mut self.enemies {
            if e.dead == 0.
                && e.pos.distance(center) < radius
                && self.map.clear(center + Vec3::Y, e.pos + Vec3::Y)
            {
                let strength = if e.is_boss() { 6. } else { 16. };
                let d = e.pos - center;
                e.push = ground(d.x, d.z).normalize_or_zero() * strength;
                e.casting = false;
                e.attack = 0.;
                e.cooldown = 0.75;
                e.hurt = 1.;
            }
        }
    }

    pub fn weapon_id(&self) -> u8 {
        if self.pistol { 1 } else { self.gun }
    }
    pub fn weapon_name(&self) -> &'static str {
        [
            "SHOTGUN",
            "PISTOL",
            "CARBINE",
            "MARKSMAN",
            "SMG",
            "HAND CANNON",
        ][self.weapon_id() as usize]
    }
    pub fn mag_capacity(&self) -> u32 {
        match self.weapon_id() {
            0 => self.capacity,
            1 => 0,
            w => [24, 6, 34, 5][w as usize - 2],
        }
    }
    pub fn magazine(&self) -> u32 {
        match self.weapon_id() {
            0 => self.ammo,
            1 => u32::MAX,
            w => self.clips[w as usize - 2],
        }
    }
    pub fn stock(&self) -> u32 {
        match self.weapon_id() {
            0 => self.reserve,
            1 => u32::MAX,
            w => self.stocks[w as usize - 2],
        }
    }
    pub fn equip(&mut self, id: u8) {
        if id >= 6 {
            return;
        }
        if !self.armory.owned[id as usize] {
            self.locked = 1.75;
            self.wanted = id;
            return;
        }
        self.locked = 0.;
        self.pistol = id == 1;
        self.gun = if self.pistol { 0 } else { id };
        self.fire_cd = self.fire_cd.clamp(0.105, 0.27);
        self.drawing = true;
        self.movement.draw = 1.;
        self.reload = 0.;
        self.buffer = 0.;
        self.events.push(Event::Swap);
    }
    fn weapon(&mut self, input: Input) {
        decay(&mut self.buffer, DT);
        let single = input.fire && !self.fire_held;
        self.fire_held = input.fire;
        let current = self.weapon_id();
        let next = if (1..=6).contains(&input.select) {
            input.select - 1
        } else if input.swap {
            (1..=6)
                .map(|step| (current + step) % 6)
                .find(|&id| self.armory.owned[id as usize])
                .unwrap_or(1)
        } else if self.magazine() == 0 && self.stock() == 0 {
            1
        } else {
            current
        };
        if next != current {
            self.equip(next);
        }
        // A tap just after a switch should survive the same draw animation
        // as a tap on the switch tick. Keep the normal fire buffer short.
        self.drawing &= self.fire_cd > 0.;
        if single {
            self.buffer = if self.drawing {
                self.fire_cd + 0.03
            } else {
                0.125
            };
        }
        let w = self.weapon_id() as usize;
        if self.reload > 0. {
            let seconds = self.reload_delay * [1., 1., 3., 3.85, 2.65, 3.6][w];
            self.reload += DT / seconds;
            if self.reload >= 1. {
                let units = (self.mag_capacity() - self.magazine()).min(self.stock());
                self.reload = 0.;
                if w == 0 && units > 0 {
                    self.reserve -= 1;
                    self.ammo += 1;
                    if units > 1 {
                        self.reload = 0.001;
                    }
                } else if w >= 2 {
                    self.stocks[w - 2] -= units;
                    self.clips[w - 2] += units;
                }
                self.events.push(Event::Shell);
            }
        }
        if (input.fire || self.buffer > 0.) && self.fire_cd == 0. && self.magazine() > 0 {
            self.buffer = 0.;
            self.reload = 0.;
            self.recoil = 1.;
            self.fire_cd = [0.48, 0.19, 0.112, 0.82, 0.069, 0.58][w] / self.fire_rate.min(3.);
            if w == 0 {
                self.ammo -= 1;
            } else if w >= 2 {
                self.clips[w - 2] -= 1;
            }
            self.shoot();
        } else if w != 1
            && self.stock() > 0
            && self.magazine() < self.mag_capacity()
            && (input.reload || self.magazine() == 0)
            && self.reload == 0.
        {
            self.reload = 0.001;
        }
    }

    // No aim correction. The central pellet follows the reticle, with nine
    // independently traced pellets around it. A second ray from the shoulder
    // prevents camera peeking from bypassing intervening cover.
    fn shoot(&mut self) {
        let eye = self.camera();
        let forward = self.forward();
        let side = right(self.yaw);
        let up = side.cross(forward);
        let origin = self.pos + Vec3::Y * 1.46;
        let mut hits = vec![Wound::default(); self.enemies.len()];
        let mut drums = Vec::new();
        self.events.push(Event::Shot {
            muzzle: self.muzzle(),
            weapon: self.weapon_id(),
            pistol: self.pistol,
        });
        let angle = self.shot_rng.unit_f32() * std::f32::consts::TAU;
        let weapon = self.weapon_id();
        for i in 0..if weapon == 0 { 10 } else { 1 } {
            let (s, c) = det::sin_cos(angle + i as f32 * 2.4);
            let radius = if weapon == 0 {
                (i as f32).sqrt() * (0.0225 - 0.013 * self.aim)
            } else {
                let hip = [0., 0., 0.009, 0.018, 0.028, 0.005][weapon as usize];
                hip * (1. - self.aim) * (0.15 + 0.85 * self.shot_rng.unit_f32())
            };
            let dir = (forward + (side * c + up * s) * radius).normalize();
            let mut reach = self.trace_world(eye, dir, 0.);
            let mut victim = None;
            let mut drum = None;
            for &base in &self.barrels {
                let center = base + Vec3::Y * 0.59;
                let d = box_hit(eye - center, dir, Vec3::new(0.38, 0.59, 0.38));
                if d < reach {
                    reach = d;
                    drum = Some(base)
                }
            }
            for (idx, e) in self.enemies.iter().enumerate() {
                if e.dead > 0.
                    || (!matches!(e.kind, 27 | 49)
                        && (e.pos - self.pos).dot(front(self.yaw)) < -0.12)
                {
                    continue;
                }
                if let Some((d, zone)) = e.hitbox(eye, dir)
                    && d < reach
                {
                    reach = d;
                    victim = Some((idx, zone));
                    drum = None;
                }
            }
            let mut pos = eye + dir * reach;
            let shot = (pos - origin).normalize_or_zero();
            let range = pos.distance(origin);
            let stop = self.trace_world(origin, shot, 0.);
            if stop + 0.04 < range {
                pos = origin + shot * stop;
                victim = None;
                drum = None;
            }
            self.events.push(Event::Impact {
                pos,
                blood: victim.is_some_and(|(_, zone)| zone != 4),
            });

            if let Some(base) = drum
                && !drums.contains(&base)
            {
                drums.push(base)
            }
            if let Some((idx, zone)) = victim {
                let e = &self.enemies[idx];
                let damage = if weapon < 2 {
                    e.pellet_damage(self.pistol, i == 0, zone, range, self.precision)
                } else {
                    e.gun_damage(weapon, zone, range, self.precision)
                };
                let damage = damage * self.damage;
                let hit = &mut hits[idx];
                if hit.pellets == 0 || damage > hit.strongest {
                    hit.strongest = damage;
                    hit.pos = pos;
                    hit.direction = shot;
                    hit.zone = zone;
                }
                hit.pellets += 1;
                if zone == 1 {
                    hit.leg += damage
                }
                hit.total += damage;
            }
        }
        // Make the central hit the last feedback event when spray catches
        // several enemies. Resolve every victim once, even for a full load.
        let main = hits
            .iter()
            .enumerate()
            .filter(|(_, h)| h.pellets > 0)
            .max_by(|(_, a), (_, b)| a.strongest.total_cmp(&b.strongest))
            .map(|(i, _)| i);
        if let Some(idx) = main {
            for (i, &wound) in hits.iter().enumerate() {
                if i != idx && wound.pellets > 0 {
                    self.wound(i, wound)
                }
            }
            self.wound(idx, hits[idx]);
        }
        self.explode(drums);
    }

    fn wound(&mut self, idx: usize, w: Wound) {
        let weapon = self.weapon_id();
        let e = &mut self.enemies[idx];
        if e.dead > 0. || e.hp <= 0. {
            return;
        }
        let head = w.zone == 2;
        self.hit = 1.;
        self.hit_zone = w.zone;
        self.headshot = head;
        // Hardened skull, exposed heart. Force precision even with a long rifle.
        let damage = w.total
            * if (e.is_boss() || e.kind == 34) && head {
                0.73
            } else {
                1.
            };
        e.hp = (e.hp - damage).max(0.);
        let kill = e.hp == 0.;
        self.events.push(Event::Hit {
            pos: w.pos,
            head,
            zone: w.zone,
            kill,
            damage: damage.round() as u32,
        });
        if damage <= 0. {
            return;
        }
        e.hurt = 1.;
        if head && matches!(e.kind, 40 | 51) && e.casting && e.attack < 0.7 {
            e.casting = false;
            e.attack = 0.;
            e.cooldown = e.cooldown.max(1.3);
            e.special = e.special.max(1.3);
        }
        if w.leg >= 3. {
            e.limp = e.limp.max(if e.is_boss() || e.is_elite() {
                0.85
            } else {
                1.9
            })
        }
        if w.zone != 5 {
            self.charge = (self.charge
                + match w.zone {
                    2 | 3 => 14,
                    4 => 2,
                    _ => 6,
                })
            .min(100);
            if !e.is_boss() {
                e.push = front(self.yaw) * if kill { 5. } else { 1.8 };
                if self.gun == 5 {
                    e.push *= 2.8;
                }
                if (head || w.zone == 3)
                    && ((!e.is_elite() && e.kind < 25)
                        || (self.gun == 5 && !matches!(e.kind, 25 | 34)))
                {
                    e.attack = 0.;
                    e.casting = false;
                    e.cooldown = 0.25;
                }
            }
        }

        if kill {
            if let Some(d) = &mut self.defense
                && d.remaining > 0
                && (e.bound || d.wave == 0 && self.pos.distance(self.kiosks[d.site].pos) <= 14.)
            {
                d.remaining -= 1;
                if d.remaining == 0 {
                    self.spawn_cd = self.spawn_cd.max(3.2);
                    self.events.push(Event::Pickup {
                        pos: self.kiosks[d.site].pos,
                        health: false,
                    });
                }
            }
            self.kills += 1;
            self.combo += 1;
            self.combo_time = 3.5;
            let points = match e.kind {
                2 | 14..=18 => 1800,
                22..=24 => 550,
                25 => 1400,
                26..=30 => 850,
                31..=34 => 610,
                36 | 38 | 40..=42 | 45 | 49 | 52 | 53 | 55 | 56 => 980,
                35.. => 640,
                0 | 1 => 100,
                7 | 12 => 210,
                _ => 155,
            } + if head || w.zone == 3 { 50 } else { 0 };
            self.score = self.score.saturating_add(points * self.combo.min(8));
            crate::ragdoll::launch(e, weapon, w.zone, w.pos, w.direction, w.pellets);
            e.attack = 0.;
            e.casting = false;
            let (kind, pos) = (e.kind, e.pos);
            crate::intercept::kill(self, kind, pos);
            crate::bounty::settle(self, idx, w.zone);
        } else if e.is_boss() && e.hp <= e.max_hp * 0.5 && e.hp + damage > e.max_hp * 0.5 {
            e.special = 0.;
            self.events.push(Event::Warning {
                pos: e.pos,
                kind: e.kind,
            });
            self.spawn_cd = self.spawn_cd.min(0.65);
        }
    }

    fn radial_damage(&mut self, center: Vec3, radius: f32, base: f32, falloff: f32) {
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            let pos = e.pos + Vec3::Y;
            let dist = pos.distance(center);
            if e.dead > 0. || dist >= radius || !self.map.clear(center, pos) {
                continue;
            }
            let total = base * (1. - falloff * dist / radius);
            self.wound(
                i,
                Wound {
                    pos,
                    direction: pos - center,
                    zone: 5,
                    total,
                    ..Default::default()
                },
            );
        }
    }

    fn discharge(&mut self) {
        self.charge = 0;
        self.invulnerable = self.invulnerable.max(0.75);
        self.events.push(Event::Discharge);
        self.repel(self.pos, self.burst_radius);
        self.radial_damage(
            self.pos + Vec3::Y,
            self.burst_radius,
            116. * self.damage,
            0.,
        );
    }

    // Drain a queue rather than recursively detonating. Overlapping blasts
    // can queue the same drum twice; removal grants exclusive detonation.
    fn explode(&mut self, mut queue: Vec<Vec3>) {
        const RADIUS: f32 = 6.5;
        while let Some(base) = queue.pop() {
            let Some(index) = self.barrels.iter().position(|&b| b == base) else {
                continue;
            };
            self.barrels.swap_remove(index);
            let center = base + Vec3::Y * 0.59;
            self.events.push(Event::Blast {
                pos: center,
                kind: 15,
            });
            self.repel(base, RADIUS);
            self.radial_damage(center, RADIUS, 248., 0.75);
            let player = self.pos + Vec3::Y * 0.7;
            let dist = player.distance(center);
            if self.invulnerable <= 0. && dist < RADIUS && self.map.clear(center, player) {
                self.hp = (self.hp - 32. * (1. - dist / RADIUS)).max(0.);
                self.hurt = 1.;
                self.invulnerable = 0.5;
                self.combo_time = 0.;
                self.combo = 0;
                self.events.push(Event::Hurt { from: center });
            }
            for &next in &self.barrels {
                if next.distance(base) < RADIUS && self.map.clear(center, next + Vec3::Y * 0.59) {
                    queue.push(next);
                }
            }
        }
    }
    pub(crate) fn trace_world(&self, p: Vec3, d: Vec3, pad: f32) -> f32 {
        let mut t = self.map.trace(p, d, pad);
        for k in &self.kiosks {
            t = t.min(box_hit(
                p - k.pos - Vec3::Y * 0.625,
                d,
                Vec3::new(0.325, 0.625, 0.325) + Vec3::splat(pad),
            ));
        }
        t
    }
}

// Slab intersection handles axis-aligned rays and exact boundary origins.
pub(crate) fn box_hit(p: Vec3, d: Vec3, h: Vec3) -> f32 {
    let mut near: f32 = 0.;
    let mut far = f32::INFINITY;
    for i in 0..3 {
        if d[i].abs() < 1e-6 {
            if p[i].abs() > h[i] {
                return f32::INFINITY;
            }
            continue;
        }
        let a = (-h[i] - p[i]) / d[i];
        let b = (h[i] - p[i]) / d[i];
        near = near.max(a.min(b));
        far = far.min(a.max(b));
        if near > far {
            return f32::INFINITY;
        }
    }
    near
}

// zone: 0 torso, 1 leg, 2 head, 3 exposed core, 4 shield/armor, 5 explosion
#[derive(Clone, Copy, Default)]
struct Wound {
    total: f32,
    strongest: f32,
    zone: u8,
    pos: Vec3,
    direction: Vec3,
    leg: f32,
    pellets: u8,
}

// Intersect rays in a local frame. Forward is positive Z in this space.
// Separate anatomical volumes keep a rooftop shot from hitting a long
// vertical cylinder under an enemy's feet.
fn ball_hit(p: Vec3, d: Vec3, r: f32) -> f32 {
    let t = -p.dot(d);
    let chord = r * r - (p + d * t).length_squared();
    if chord < 0. || t < 0. {
        f32::INFINITY
    } else {
        (t - chord.sqrt()).max(0.)
    }
}

impl Enemy {
    // Inverse-transform a ray once per hunter, then scale into the unit
    // sphere for each anatomical region. Use the original ray parameter
    // for fair depth comparisons against armor, scenery and other actors.
    fn local_hunter_hit(&self, eye: Vec3, ray: Vec3) -> Option<(f32, u8)> {
        let yaw = self.gait.facing.unwrap_or(self.yaw);
        let (x, z) = (right(yaw), front(yaw));
        let project = |v: Vec3| Vec3::new(v.dot(x), v.y, v.dot(z));
        let o = project(eye - self.pos);
        let d = project(ray);
        let mut best = (f32::INFINITY, 0);
        let mut shape = |at: [f32; 3], size: [f32; 3], zone| {
            let radii = Vec3::from_array(size);
            let q = (o - Vec3::from_array(at)) / radii;
            let v = d / radii;
            let length = v.length();
            let t = ball_hit(q, v / length, 1.) / length;
            if t < best.0 {
                best = (t, zone);
            }
        };
        let (head, skull) = self.hunter_head();
        shape(head, skull, 2);
        match self.kind {
            35 => {
                shape([0., 1.02, -0.05], [0.28, 0.55, 0.35], 0);
                for sign in [-1., 1.] {
                    shape([sign * 1.03, 1.74, -0.05], [0.95, 0.71, 0.12], 0);
                    shape([sign * 0.92, 0.91, -0.08], [0.55, 0.5, 0.13], 1);
                }
            }
            36 => {
                shape([0., 1.42, -0.36], [0.96, 1.28, 1.28], 4);
                shape([0., 0.26, 0.06], [0.86, 0.29, 1.59], 1);
                for s in [-1., 1.] {
                    shape([s * 0.48, 1.59, 1.14], [0.17, 0.19, 0.18], 3);
                }
            }
            37 => {
                shape([0., 1.14, 0.01], [0.35, 0.45, 0.99], 0);
                for s in [-1., 1.] {
                    for k in [-1., 1.] {
                        shape([s * 0.23, 0.48, k * 0.62], [0.13, 0.48, 0.18], 1);
                    }
                }
            }
            38 => {
                shape([0., 1.16, -0.12], [1.06, 0.75, 1.05], 4);
                shape([0., 0.63, 0.], [0.91, 0.41, 1.04], 0);
                for s in [-1., 1.] {
                    shape([s * 1.1, 0.46, 0.], [0.20, 0.46, 0.92], 1);
                }
            }
            39 => {
                shape([0., 1.65, -0.04], [0.40, 0.48, 0.75], 0);
                shape([0., 0.82, -0.55], [0.35, 0.82, 0.33], 1);
                for s in [-1., 1.] {
                    shape([s * 0.62, 0.8, 0.50], [0.15, 0.84, 0.19], 1);
                }
            }
            40 => {
                shape([0., 0.86, -0.19], [0.93, 0.81, 1.01], 0);
                for s in [-1., 1.] {
                    shape([s * 0.64, 0.22, 0.24], [0.23, 0.23, 0.65], 1);
                }
            }
            41 => {
                shape([0., 0.97, -0.32], [0.74, 0.76, 1.56], 4);
                shape([0., 0.48, -0.16], [0.68, 0.45, 1.36], 0);
                for s in [-1., 1.] {
                    shape([s * 0.68, 0.31, 0.15], [0.15, 0.35, 1.04], 1);
                }
            }
            42 => {
                shape([0., 1.37, 0.04], [0.78, 1.01, 0.84], 4);
                shape([0., 0.52, -0.28], [0.98, 0.56, 1.03], 4);
                for s in [-1., 1.] {
                    shape([s * 0.54, 0.76, 0.89], [0.19, 0.31, 0.18], 1);
                }
            }
            43 => {
                shape([0., 0.97, 0.], [0.30, 0.58, 0.31], 0);
                for s in [-1., 1.] {
                    shape([s * 0.20, 0.4, -0.05], [0.17, 0.43, 0.25], 1);
                }
            }
            44 => {
                shape([0., 0.28, -0.05], [1.08, 0.29, 0.92], 0);
                for s in [-1., 1.] {
                    shape([s * 1.03, 0.25, 0.51], [0.175, 0.26, 0.56], 1);
                }
            }
            45 => {
                shape([0., 1.26, -0.14], [1.30, 0.64, 1.01], 0);
                for i in -2..=2 {
                    let t = i as f32;
                    shape(
                        [t * 0.66, 0.41, 0.92 - 0.08 * t * t],
                        [0.246, 0.41, 0.23],
                        1,
                    );
                    if i != 0 {
                        shape([t * 0.58, 0.95, 0.70 - 0.06 * t * t], [0.25, 0.51, 0.28], 0);
                    }
                }
            }
            46 => {
                shape([0., 1.06, 0.], [0.35, 0.69, 0.28], 0);
                shape([0.33, 2.08, -0.01], [0.23, 0.19, 0.17], 0);
                for s in [-1., 1.] {
                    shape([s * 0.14, 0.34, -0.02], [0.128, 0.34, 0.15], 1);
                }
            }
            47 => {
                // Each of the four faces counts as a headshot.
                for (y, z) in [(2.35, 0.48), (1.93, 0.36), (1.71, 0.27)] {
                    shape([0., y, z], [0.16, 0.15, 0.17], 2);
                }
                shape([0., 1.24, 0.08], [0.34, 0.43, 0.24], 0);
                for s in [-1., 1.] {
                    shape([s * 0.13, 0.51, -0.11], [0.12, 0.52, 0.17], 1);
                }
            }
            48 => {
                // Only the leather fronts are armored. The tangle of
                // arms at the back and the eyes in the seams are exposed.
                shape([0., 1.04, -0.38], [0.58, 0.71, 0.21], 0);
                for s in [-1., 1.] {
                    shape([s * 0.92, 0.33, 0.], [0.21, 0.34, 0.75], 1);
                }
                shape([0.09, 0.99, 0.41], [0.10, 0.068, 0.085], 3);
                shape([0.07, 1.31, 0.34], [0.10, 0.067, 0.085], 3);
            }
            49 => {
                for s in [-1., 1.] {
                    shape([s * 0.68, 0.14, -1.30], [0.17, 0.16, 1.95], 1);
                }
            }
            50 => {
                shape([0., 1.08, 0.04], [0.31, 0.55, 0.32], 0);
                for s in [-1., 1.] {
                    shape([s * 0.31, 1.46, 0.43], [0.11, 0.25, 0.15], 0);
                    shape([s * 0.19, 0.38, -0.09], [0.13, 0.39, 0.27], 1);
                }
            }
            51 => {
                shape([0., 1.07, 0.], [0.31, 0.47, 0.25], 0);
                shape([0., 1.02, 0.29], [0.27, 0.17, 0.15], 3);
                shape([0., 0.43, 0.], [0.25, 0.43, 0.21], 1);
            }
            52 => {
                shape([0., 0.93, -0.16], [0.55, 0.61, 0.86], 0);
                shape([0., 0.27, -1.18], [0.31, 0.26, 0.76], 0);
                for s in [-1., 1.] {
                    shape([s * 0.52, 0.43, 0.48], [0.16, 0.46, 0.31], 1);
                    shape([s * 0.39, 0.34, -0.65], [0.17, 0.37, 0.24], 1);
                }
            }
            53 => {
                shape([0., 1.03, -0.24], [0.84, 0.54, 1.02], 0);
                for s in [-1., 1.] {
                    for z in [-0.77, 0., 0.66] {
                        shape([s * 0.68, 0.42, z], [0.13, 0.44, 0.16], 1);
                    }
                }
            }
            54 => {
                shape([0., 1.44, -0.03], [0.32, 0.47, 0.26], 0);
                shape([0., 0.79, -0.05], [0.34, 0.64, 0.33], 0);
                for s in [-1., 1.] {
                    shape([s * 0.14, 0.18, 0.], [0.13, 0.19, 0.15], 1);
                }
            }
            55 => {
                shape([0., 1.35, -0.41], [0.43, 0.76, 0.33], 0);
                shape([-0.32, 1.06, 0.05], [0.16, 0.55, 0.17], 0);
                for s in [-1., 1.] {
                    shape([s * 0.29, 0.48, -0.39], [0.12, 0.48, 0.24], 1);
                }
            }
            56 => {
                shape([0., 1.07, 0.23], [0.28, 0.43, 0.24], 0);
                for s in [-1., 1.] {
                    // The watching eyes belong to the upholstery.
                    shape([s * 0.438, 1.616, 0.089], [0.19, 0.15, 0.17], 3);
                    shape([s * 0.47, 1.36, -0.22], [0.29, 0.66, 0.34], 4);
                    shape([s * 0.52, 0.82, 0.14], [0.21, 0.25, 0.5], 4);
                    shape([s * 0.16, 0.36, 0.57], [0.15, 0.38, 0.15], 1);
                }
            }
            _ => unreachable!(),
        }
        // Flat surfaces need square corners. Keep these depth-tested
        // against the faces, eyes and limbs protruding from them.
        let mut slab = |center: Vec3, half: Vec3, zone| {
            let t = box_hit(o - center, d, half);
            if t < best.0 {
                best = (t, zone);
            }
        };
        match self.kind {
            48 => {
                for (y, w, h, depth) in [
                    (0.58, 0.73, 0.35, 0.46),
                    (1.10, 0.69, 0.17, 0.41),
                    (1.42, 0.52, 0.15, 0.34),
                    (1.72, 0.37, 0.15, 0.25),
                ] {
                    slab(Vec3::Y * y, Vec3::new(w, h, depth), 4);
                }
            }
            49 => {
                // The hem gathers by 72 cm before the bite.
                let tuck =
                    (self.attack / 0.50).min(1.) * ((0.69 - self.attack) / 0.17).clamp(0., 1.);
                let half = 2.06 - tuck * 0.36;
                slab(
                    Vec3::new(0., 0.40, 0.51 - half),
                    Vec3::new(0.67, 0.21, half),
                    0,
                );
            }
            55 => {
                slab(Vec3::new(0.12, 1.19, 0.), Vec3::new(0.36, 1.19, 0.08), 4);
                slab(
                    Vec3::new(-0.44, 1.19, -0.15),
                    Vec3::new(0.05, 1.19, 0.07),
                    4,
                );
            }
            56 => {
                slab(Vec3::new(0., 0.52, 0.), Vec3::new(0.67, 0.25, 0.57), 4);
                slab(Vec3::new(0., 1.26, -0.34), Vec3::new(0.44, 0.69, 0.18), 4);
            }
            _ => {}
        }
        best.0.is_finite().then_some(best)
    }

    fn hitbox(&self, eye: Vec3, ray: Vec3) -> Option<(f32, u8)> {
        if self.kind >= 35 {
            return self.local_hunter_hit(eye, ray);
        }
        if self.kind >= 25 {
            let mut nearest = (f32::INFINITY, 0u8);
            let mut part = |center: Vec3, radius: f32, zone: u8| {
                let dist = ball_hit(eye - center, ray, radius);
                if dist < nearest.0 {
                    nearest = (dist, zone);
                }
            };
            let f = front(self.yaw);
            let side = right(self.yaw);
            let at = |y: f32, z: f32| self.pos + Vec3::Y * y + f * z;
            match self.kind {
                25 => {
                    part(self.head_center(), 0.37, 2);
                    part(at(1.83, 0.28), 0.31, 3);
                    part(at(2.18, 0.), 0.46, 0);
                    part(at(1.5, 0.), 0.35, 0);
                    for sign in [-1., 1.] {
                        for h in [0.24, 0.56, 0.88, 1.2] {
                            part(at(h, 0.) + side * sign * 0.23, 0.21, 1);
                        }
                        for h in [1.04, 1.38, 1.72, 2.06] {
                            part(at(h, 0.08) + side * sign * 0.61, 0.22, 1);
                        }
                    }
                }
                26 => {
                    part(self.head_center(), 0.46, 2);
                    part(at(0.61, -0.39), 0.54, 0);
                    part(at(0.64, 0.25), 0.36, 3);
                    for sign in [-1., 1.] {
                        for z in [-0.41, 0., 0.41] {
                            part(at(0.43, z) + side * sign * 0.66, 0.24, 1);
                        }
                    }
                }
                28 => {
                    part(self.head_center(), 0.245, 2);
                    part(at(1.96, 0.79), 0.215, 0);
                    for z in [-0.52, 0., 0.51] {
                        part(at(1.41, z), 0.43, 0);
                    }
                    for sign in [-1., 1.] {
                        for z in [-0.57, 0.5] {
                            for y in [0.18, 0.49, 0.79, 1.08] {
                                part(at(y, z) + side * sign * 0.21, 0.164, 1);
                            }
                        }
                    }
                }
                29 => {
                    part(self.head_center(), 0.228, 2);
                    part(at(1., -0.31), 0.76, 0);
                    for sign in [-1., 1.] {
                        part(at(0.79, 0.21) + side * sign * 0.84, 0.36, 1);
                        part(at(0.31, 0.51) + side * sign * 1.02, 0.27, 1);
                        for y in [0.49, 0.97, 1.45] {
                            part(at(y, 0.75) + side * sign * 0.51, 0.25, 4);
                        }
                    }
                    for y in [0.21, 1.79] {
                        part(at(y, 0.73), 0.34, 4);
                    }
                }
                30 => {
                    part(self.head_center(), 0.212, 2);
                    for (x, y, z) in [
                        (-0.72, 2.98, 0.41),
                        (-0.35, 2.72, 0.65),
                        (-1.02, 2.54, 0.36),
                        (-0.78, 2.05, 0.61),
                        (0.56, 2.94, 0.50),
                        (0.98, 2.59, 0.41),
                        (0.68, 2., 0.66),
                    ] {
                        part(at(y, z) + side * x, 0.195, 2);
                    }
                    for y in [0.38, 0.85, 1.28, 1.71, 2.06] {
                        part(
                            at(y, 0.),
                            if y < 1. { 0.39 } else { 0.285 },
                            if y < 1. { 1 } else { 0 },
                        );
                    }
                }
                31 => {
                    part(self.head_center(), 0.23, 2);
                    part(at(0.68, 0.), 0.45, 0);
                    for sign in [-1., 1.] {
                        part(at(1.41, 0.41) + side * sign * 0.72, 0.55, 0);
                        part(at(0.98, 0.31) + side * sign * 0.49, 0.24, 0);
                        for y in [0.19, 0.46, 0.71] {
                            part(at(y, 0.31) + side * sign * 0.89, 0.167, 1);
                        }
                    }
                }
                32 => {
                    part(self.head_center(), 0.3185, 2);
                    part(at(1.98, 0.), 0.71, 0);
                    for sign in [-1., 1.] {
                        part(at(1.87, 0.) + side * sign * 0.66, 0.41, 0);
                        for y in [0.67, 1.08, 1.42] {
                            part(at(y, 0.11) + side * sign * 0.46, 0.28, 1);
                        }
                    }
                }
                33 => {
                    part(self.head_center(), 0.25, 2);
                    for z in [-0.51, 0., 0.48] {
                        part(at(1.17, z), 0.32, 0);
                    }
                    for sign in [-1., 1.] {
                        for z in [-0.66, 0.74] {
                            for y in [0.17, 0.46, 0.76, 1.02] {
                                part(at(y, z) + side * sign * 0.41, 0.153, 1);
                            }
                        }
                    }
                }
                34 => {
                    part(self.head_center(), 0.45, 2);
                    part(at(1.75, 0.), 0.65, 0);
                    part(at(1.19, -0.22), 0.5, 0);
                    for sign in [-1., 1.] {
                        for y in [0.20, 0.56, 0.91] {
                            part(at(y, -0.26) + side * sign * 0.34, 0.214, 1);
                        }
                        for y in [0.51, 0.95, 1.39, 1.76] {
                            part(at(y, 0.38) + side * sign * 0.91, 0.263, 0);
                        }
                    }
                }
                _ => {
                    part(self.head_center(), 0.44, 2);
                    part(at(1.02, 0.), 0.40, 0);
                    part(at(0.59, 0.), 0.48, 0);
                    for (i, &pos) in self.train.iter().enumerate() {
                        if pos != Vec3::ZERO {
                            let scale = 1. - i as f32 * 0.059;
                            part(pos + Vec3::Y * (0.60 * scale), 0.46 * scale, 0);
                        }
                    }
                }
            }
            return nearest.0.is_finite().then_some(nearest);
        }
        let delta = eye - self.pos;
        let rig = self.rig();
        let scale = if rig == 2 { 1.65 } else { 1. };
        let center = delta - Vec3::Y * (0.92 * scale);
        let along = -ray.dot(center);
        if along < 0. || (center + ray * along).length_squared() > 1.5 * scale * scale {
            return None;
        }
        let f = front(self.yaw);
        let r = right(self.yaw);
        let local = |d: Vec3| Vec3::new(d.dot(r), d.y, d.dot(f));
        let p = local(delta);
        let d = local(ray);
        let mut best = (f32::INFINITY, 0u8);
        let mut test = |distance: f32, zone: u8| {
            if distance < best.0 {
                best = (distance, zone)
            }
        };
        if self.kind == 7 && d.z < 0. {
            let shield = Vec3::new(0., 1.02, 0.52);
            test(box_hit(p - shield, d, Vec3::new(0.41, 0.50, 0.045)), 4);
        }
        test(
            ball_hit(eye - self.head_center(), ray, [0.232, 0.235, 0.37][rig]),
            2,
        );
        if matches!(self.kind, 2 | 5 | 8 | 11 | 12 | 14..=18 | 22..=24) {
            let core = Vec3::new(0., [1.26, 1.12, 2.10][rig], [0.23, 0.38, 0.44][rig]);
            test(ball_hit(p - core, d, [0.21, 0.22, 0.36][rig]), 3);
        }

        let runner = rig == 1;
        let bulk = if matches!(self.kind, 2 | 8 | 12 | 14..=18 | 22..=24) {
            1.28
        } else {
            1.
        };
        let width = bulk * scale;
        let chest = Vec3::new(
            0.,
            if runner { 0.99 } else { 1.075 },
            if runner { 0.18 } else { 0.075 },
        ) * scale;
        let torso = Vec3::new(
            0.287 * width,
            if runner { 0.275 } else { 0.325 } * scale,
            0.22 * width,
        );
        let plated = matches!(self.kind, 2 | 10 | 12 | 14..=18 | 22..=24) && d.z < -0.35;
        test(box_hit(p - chest, d, torso), if plated { 4 } else { 0 });
        let gait = det::sin(self.stride) * self.speed.min(1.);
        for sign in [-1., 1.] {
            let leg = Vec3::new(sign * 0.134 * bulk, 0.38, 0.06 + sign * gait * 0.15) * scale;
            test(
                box_hit(
                    p - leg,
                    d,
                    Vec3::new(0.137 * width, 0.38 * scale, 0.208 * scale),
                ),
                1,
            );
        }
        best.0.is_finite().then_some(best)
    }

    fn gun_damage(&self, weapon: u8, zone: u8, range: f32, precision: f32) -> f32 {
        let (power, reach, head, plate) = match weapon {
            2 => (29., 32., 2.9, 0.5),
            3 => (74., 75., 4.25, 0.68),
            4 => (17., 12., 2.45, 0.26),
            5 => (89., 19., 2.55, 0.94),
            _ => unreachable!(),
        };
        let factor = match zone {
            1 => 0.48,
            2 => head * precision,
            3 => head * 0.84 * precision,
            4 if self.kind == 7 => 0.,
            4 => plate,
            _ => 1.,
        };
        power * factor * (1. - ((range - reach) / (reach * 1.82)).clamp(0., 0.72))
    }
    fn pellet_damage(
        &self,
        pistol: bool,
        center: bool,
        zone: u8,
        range: f32,
        precision: f32,
    ) -> f32 {
        let base = if pistol {
            33.
        } else if center {
            32.
        } else {
            10.5
        };
        let falloff = if pistol {
            1. - ((range - 23.) / 72.).clamp(0., 0.55)
        } else {
            1. - ((range - 5.) / 25.).clamp(0., 0.82)
        };
        let factor = match zone {
            1 => {
                if pistol {
                    0.56
                } else {
                    0.40
                }
            }
            2 => precision * if pistol { 3.15 } else { 2.85 },
            3 => precision * if pistol { 2.35 } else { 2.2 },
            4 if self.kind == 7 => 0.,
            4 => {
                if pistol {
                    0.47
                } else {
                    0.34
                }
            }
            _ => 1.,
        };
        base * falloff * factor
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn quiet() -> Game {
        let mut g = Game::new(7);
        g.armory.owned.fill(true);
        g.armory.cases.clear();
        g.clips = [24, 6, 34, 5];
        g.stocks = g.clips;
        g.enemies.clear();
        g.barrels.clear();
        g.pickups.clear();
        g.spawn_cd = 999.;
        g
    }
    fn wait(g: &mut Game, ticks: usize) {
        for _ in 0..ticks {
            g.tick(Input::default())
        }
    }

    #[test]
    fn district_hunters_have_aimable_faces_and_distinct_outlines() {
        for k in 35..KIND_COUNT as u8 {
            let mut e = Enemy::new(k, Vec3::ZERO);
            for yaw in [0., 1., 2.9] {
                e.yaw = yaw;
                let f = front(yaw);
                assert_eq!(
                    e.hitbox(e.head_center() + f * 7., -f).map(|hit| hit.1),
                    Some(2),
                    "hunter {k}"
                );
                assert!(
                    e.hitbox(e.head_center() + Vec3::Y * 4. + f * 7., -f)
                        .is_none()
                );
            }
        }
        let zone = |k, y| {
            Enemy::new(k, Vec3::ZERO)
                .hitbox(Vec3::new(0., y, -8.), Vec3::Z)
                .map(|x| x.1)
        };
        for k in [36, 38, 42] {
            assert_eq!(zone(k, 1.62), Some(4));
        }
        assert_eq!(zone(44, 0.94), None);
        assert_eq!(zone(46, 1.93), None); // Hollow hood.
    }

    #[test]
    fn hotel_silhouettes_and_weak_points_turn_with_the_model() {
        let zone = |kind, x, y| {
            Enemy::new(kind, Vec3::ZERO)
                .hitbox(Vec3::new(x, y, -7.), Vec3::Z)
                .map(|(_, zone)| zone)
        };
        for y in [1.71, 1.93, 2.16, 2.35] {
            assert_eq!(zone(47, 0., y), Some(2));
        }
        assert_eq!(zone(48, -0.45, 1.11), Some(4));
        assert_eq!(zone(48, 0.09, 0.99), Some(3));
        assert_eq!(zone(49, 0., 1.2), None);
        assert_eq!(zone(51, 0., 1.02), Some(3));
        assert_eq!(zone(55, 0.15, 1.76), Some(4));
        assert_eq!(zone(56, 0.438, 1.616), Some(3));
        let mut rug = Enemy::new(49, Vec3::new(4., 6., -2.));
        rug.gait.facing = Some(std::f32::consts::FRAC_PI_2);
        let from = rug.pos + Vec3::new(-3.4, 0.37, -4.);
        assert_eq!(rug.hitbox(from, Vec3::Z).unwrap().1, 0);
        rug.attack = 0.5;
        assert!(rug.hitbox(from, Vec3::Z).is_none());
        let mut bed = Enemy::new(53, Vec3::ZERO);
        bed.attack = 0.66;
        assert!(bed.head_center().y < 0.9);
        assert_eq!(
            bed.hitbox(bed.head_center() - Vec3::Z * 6., Vec3::Z)
                .unwrap()
                .1,
            2
        );
        let mut door = Enemy::new(55, Vec3::ZERO);
        door.attack = 0.7;
        assert_eq!(
            door.hitbox(door.head_center() - Vec3::Z * 6., Vec3::Z)
                .unwrap()
                .1,
            4,
            "the door screens the withdrawn face during the slam"
        );
        for kind in 47..KIND_COUNT as u8 {
            let mut e = Enemy::new(kind, rug.pos);
            e.gait.facing = Some(1.7);
            let eye = e.head_center() + front(1.7) * 4.;
            assert_eq!(e.hitbox(eye, -front(1.7)).unwrap().1, 2, "{kind}");
        }
    }

    #[test]
    fn linen_can_be_interrupted_and_lullaby_fades() {
        let mut g = quiet();
        g.spawn(51, g.pos - Vec3::Z * 6.);
        g.enemies[0].attack = 0.54;
        g.enemies[0].casting = true;
        g.wound(
            0,
            Wound {
                zone: 2,
                total: 33.,
                ..Default::default()
            },
        );
        let e = &g.enemies[0];
        assert!(!e.casting && e.attack == 0. && e.cooldown >= 1.3);
        g.enemies.clear();
        g.drowsy = 1.;
        wait(&mut g, 60);
        assert!((g.drowsy - 0.5).abs() < 0.001);
        wait(&mut g, 61);
        assert_eq!(g.drowsy, 0.);
        g.drowsy = 1.;
        g.begin_night();
        assert_eq!(g.drowsy, 0.);
    }

    #[test]
    fn nightmare_weak_points_and_trailing_hits() {
        for kind in 25..=34 {
            let mut e = Enemy::new(kind, Vec3::ZERO);
            assert_eq!(
                e.hitbox(e.head_center() - Vec3::Z * 8., Vec3::Z).unwrap().1,
                2
            );
            assert_ne!(
                e.hitbox(
                    Vec3::new(0., if kind == 33 { 1.15 } else { 0.63 }, -8.),
                    Vec3::Z
                )
                .map(|v| v.1),
                Some(2)
            );
            if kind == 27 {
                e.train[2] = Vec3::new(2., 0., 2.);
                assert_eq!(e.hitbox(Vec3::new(2., 0.55, -8.), Vec3::Z).unwrap().1, 0);
            }
        }
    }
    #[test]
    fn only_found_guns_can_be_drawn() {
        let mut g = Game::new(7);
        for id in 2..6 {
            g.equip(id);
            assert_eq!(g.weapon_id(), 0);
        }
        for i in 1..=8 {
            g.weapon(Input {
                swap: true,
                ..Default::default()
            });
            assert_eq!(g.weapon_id(), i % 2);
        }
        assert_eq!(g.stocks, [0; 4]);
        let case = g.armory.cases[0];
        g.pos = case.pos;
        crate::armory::collect(&mut g);
        g.equip(case.gun);
        assert_eq!(g.weapon_id(), case.gun);
        assert_eq!(g.magazine(), g.mag_capacity());
    }
    #[test]
    fn anatomy_matches_all_twenty_five_rigs() {
        for kind in 0..25 {
            let e = Enemy::new(kind, Vec3::ZERO);
            assert!(e.pace() > 0. && e.radius() > 0.);
            let rig = e.rig();
            let zone = |y| e.hitbox(Vec3::new(0., y, -10.), Vec3::Z).unwrap().1;
            assert_eq!(zone(e.head_center().y), 2, "head of kind {kind}");
            assert_eq!(zone(0.25), 1, "leg of kind {kind}");
            if matches!(kind, 2 | 5 | 8 | 11 | 12 | 14..=18 | 22..=24) {
                assert_eq!(zone([1.26, 1.12, 2.1][rig]), 3, "core of kind {kind}");
            } else if kind == 7 {
                assert_eq!(zone(1.), 4);
                assert_eq!(e.hitbox(Vec3::new(0., 1., 10.), Vec3::NEG_Z).unwrap().1, 0);
            } else {
                assert_eq!(zone(1.), if kind == 10 { 4 } else { 0 });
            }
            assert!(e.hitbox(Vec3::new(1.2, 1., -10.), Vec3::Z).is_none());
        }
    }

    fn fire_at(g: &mut Game, y: f32, kind: u8, pistol: bool) {
        g.pistol = pistol;
        g.spawn(kind, ground(0.62, 2.6));
        g.pitch = det::atan2(y - 1.6, 7.4);
        g.shoot()
    }

    #[test]
    fn aim_and_weapon_change_outcome() {
        let scene = quiet();
        let mut legs = scene.clone();
        fire_at(&mut legs, 0.3, 0, true);
        assert_eq!(legs.hit_zone, 1);
        assert!(legs.enemies[0].limp > 1.);
        let mut body = scene.clone();
        fire_at(&mut body, 1., 0, true);
        assert_eq!(body.hit_zone, 0);
        assert!(body.enemies[0].hp > 0. && body.enemies[0].hp < legs.enemies[0].hp);
        let mut shield = scene.clone();
        fire_at(&mut shield, 1., 7, true);
        assert_eq!(shield.hit_zone, 4);
        assert_eq!(shield.enemies[0].hp, shield.enemies[0].max_hp);
        let mut core = scene.clone();
        fire_at(&mut core, 1.26, 12, true);
        assert_eq!(core.hit_zone, 3);
        assert!(core.enemies[0].hp > 0.);
        for pistol in [false, true] {
            let mut g = scene.clone();
            fire_at(&mut g, 1.58, 0, pistol);
            assert_eq!(g.kills, 1);
            assert!(g.headshot);
            let count = g
                .events
                .iter()
                .filter(|ev| matches!(ev, Event::Impact { .. }))
                .count();
            assert_eq!(count, if pistol { 1 } else { 10 });
            let enemy = &g.enemies[0];
            let damage = |range| enemy.pellet_damage(pistol, true, 0, range, 1.);
            assert!(damage(5.) > damage(40.));
        }
    }

    #[test]
    fn aimed_rifles_smg_and_cannon_respect_anatomy_and_armor() {
        let scene = quiet();
        let shot = |weapon, y: f32, kind| {
            let mut g = scene.clone();
            g.equip(weapon);
            g.aim = 1.;
            g.spawn(kind, ground(0.46, 2.6));
            g.pitch = det::atan2(y - 1.6, 7.4);
            g.shoot();
            let e = &g.enemies[0];
            assert!(g.hit > 0.);
            (g.hit_zone, e.max_hp - e.hp, g.kills)
        };
        for (w, power) in [(2, 29.), (3, 74.), (4, 17.), (5, 89.)] {
            let (zone, dmg, kills) = shot(w, 1., 0);
            assert_eq!((zone, kills), (0, u32::from(w == 5)));
            assert_eq!(dmg, f32::min(power, 78.));
            let (zone, dmg, kills) = shot(w, 0.3, 0);
            assert_eq!((zone, kills), (1, 0));
            assert!(dmg > 0. && dmg < power * 0.5);
            let (zone, _, kills) = shot(w, 1.58, 0);
            assert_eq!((zone, kills), (2, u32::from(w != 4)));
            assert_eq!(shot(w, 1., 7), (4, 0., 0));
            let (zone, plated, _) = shot(w, 1., 10);
            assert_eq!(zone, 4);
            assert!(plated < power && (plated > power * 0.9) == (w == 5));
            assert!(Enemy::new(0, Vec3::ZERO).gun_damage(w, 0, 100., 1.) < power);
        }
    }

    #[test]
    fn swapping_and_reloading_preserve_each_magazine_and_tapped_fire() {
        let mut g = quiet();
        for id in 3..=6 {
            g.tick(Input {
                select: id,
                fire: true,
                ..Input::default()
            });
            wait(&mut g, 20);
            assert_eq!(g.weapon_id(), id - 1);
            assert_eq!(g.magazine(), g.mag_capacity() - 1);
            assert_eq!(g.stock(), g.mag_capacity());
            g.tick(Input {
                reload: true,
                ..Input::default()
            });
            wait(&mut g, 5);
            assert!(g.reload > 0.);
            g.tick(Input {
                swap: true,
                ..Input::default()
            });
            assert_eq!(g.weapon_id(), id % 6);
            assert_eq!(g.reload, 0.);
        }
        for id in 3..=6 {
            g.tick(Input {
                select: id,
                reload: true,
                ..Input::default()
            });
            assert_eq!(g.magazine(), g.mag_capacity() - 1);
            wait(&mut g, 100);
            assert_eq!(g.magazine(), g.mag_capacity());
            assert_eq!(g.stock(), g.mag_capacity() - 1);
        }
    }

    #[test]
    fn pistol_placement_and_threat_set_shots_to_kill() {
        let shots = |y, kind, threat, precision| {
            let mut g = quiet();
            g.threat = threat;
            g.precision = precision;
            fire_at(&mut g, y, kind, true);
            for count in 1..=16 {
                if g.kills == 1 {
                    return count;
                }
                g.shoot();
            }
            panic!("no kill at height {y}");
        };
        assert_eq!(shots(1.58, 0, 1., 1.), 1);
        assert_eq!(shots(1., 0, 1., 1.), 3);
        assert_eq!(shots(0.3, 0, 1., 1.), 5);
        assert_eq!(shots(1.58, 12, 1., 1.), 3);
        assert_eq!(shots(1.58, 0, 5., 1.), 2);
        assert_eq!(shots(1.58, 0, 5., 1.35), 1);
    }

    #[test]
    fn plated_chests_reward_flanking_and_shields_stop_both_weapons() {
        for pistol in [false, true] {
            let mut g = quiet();
            g.aim = 1.;
            fire_at(&mut g, 1., 7, pistol);
            assert_eq!(g.enemies[0].hp, g.enemies[0].max_hp);
            assert_eq!(g.charge, 0);
            g.enemies[0].yaw += std::f32::consts::PI;
            g.shoot();
            assert!(g.enemies[0].hp < g.enemies[0].max_hp);
            let mut g = quiet();
            g.aim = 1.;
            fire_at(&mut g, 1., 10, pistol);
            let hp = g.enemies[0].hp;
            let front = g.enemies[0].max_hp - hp;
            assert!(front > 0.);
            g.enemies[0].yaw += std::f32::consts::PI;
            g.shoot();
            assert!(hp - g.enemies[0].hp > front);
        }
    }

    #[test]
    fn no_autoaim_through_open_space_or_cover() {
        let mut g = quiet();
        g.pistol = true;
        g.spawn(0, ground(1.21, 2.6));
        g.shoot();
        assert_eq!(g.hit, 0.);
        g.pos = ground(-9., -7.);
        g.spawn(0, ground(-8.38, -12.));
        g.shoot();
        assert_eq!(g.hit, 0.);
    }

    #[test]
    fn barrels_chain_once_and_cover_blocks_damage() {
        let mut g = quiet();
        g.pistol = true;
        g.pitch = det::atan2(-1., 4.);
        g.barrels = vec![
            ground(0.62, 6.),
            ground(0.62, 1.),
            ground(0.62, -4.),
            ground(-14., 14.),
        ];
        g.spawn(0, ground(1., -5.));
        g.shoot();
        assert_eq!(g.barrels.len(), 1);
        assert_eq!(g.kills, 1);
        assert!(g.hp < 100.);
        assert_eq!(
            g.events
                .iter()
                .filter(|e| matches!(e, Event::Blast { kind: 15, .. }))
                .count(),
            3
        );
        let first = ground(-9., -7.);
        let second = ground(-9., -11.);
        g.barrels = vec![first, second];
        g.explode(vec![first]);
        assert_eq!(g.barrels, vec![second]);
    }

    #[test]
    fn reload_buffer_and_fallback() {
        let mut g = quiet();
        g.ammo = 0;
        wait(&mut g, 28);
        assert_eq!((g.ammo, g.reserve), (1, 17));
        g.fire_cd = 0.07;
        g.tick(Input {
            fire: true,
            ..Input::default()
        });
        assert_eq!(g.ammo, 1);
        wait(&mut g, 4);
        assert_eq!(g.ammo, 0);
        assert_eq!(g.reload, 0.);
        g.reserve = 0;
        wait(&mut g, 20);
        assert!(g.pistol);
        g.tick(Input {
            fire: true,
            ..Input::default()
        });
        assert!(
            g.events
                .iter()
                .any(|ev| matches!(ev, Event::Shot { pistol: true, .. }))
        );
    }

    #[test]
    fn itinerary_pressure_and_kiosk_progress_persist() {
        let mut g = Game::at(51, 3, false);
        assert_eq!(g.map.id, 3);
        let mut visited = [false; 6];
        for _ in 0..6 {
            assert!(!visited[g.map.id as usize]);
            visited[g.map.id as usize] = true;
            assert_eq!(g.time, 0.);
            assert_eq!(g.powered(), 0);
            assert!(g.kiosks[1].pos.y > 0.);
            assert_eq!(g.barrels, g.map.drums);
            for k in g.kiosks {
                g.pos = k.pos + Vec3::Z;
                for _ in 0..45 {
                    g.objectives()
                }
                let d = g.defense.unwrap();
                assert_eq!(d.wave, g.powered() as u8);
                let charge = g.kiosks[d.site].progress;
                for _ in 0..90 {
                    g.objectives();
                }
                assert_eq!(g.kiosks[d.site].progress, charge);
                for _ in 0..d.remaining {
                    let id = g
                        .enemies
                        .iter()
                        .position(|e| e.dead == 0. && (d.wave == 0 || e.bound))
                        .unwrap();
                    g.wound(
                        id,
                        Wound {
                            total: 1e6,
                            zone: 2,
                            ..Default::default()
                        },
                    );
                }
                assert_eq!(g.defense.unwrap().remaining, 0);
                g.pos = Vec3::ZERO;
                g.objectives();
                g.pos = k.pos + Vec3::Z;
                for _ in 0..72 {
                    g.objectives()
                }
            }
            assert_eq!(g.powered(), 3);
            assert_eq!(g.phase, Phase::Boss);
            let boss = g.enemies.iter().position(|e| e.is_boss()).unwrap();
            g.wound(
                boss,
                Wound {
                    total: 1e6,
                    zone: 2,
                    ..Default::default()
                },
            );
            g.objectives();
            assert_eq!(g.phase, Phase::Exit);
            g.pos = EXIT;
            g.objectives();
            assert_eq!(g.phase, Phase::Upgrade);
            let threat = g.threat;
            let elapsed = g.elapsed;
            g.choose(1);
            assert_eq!(g.elapsed, elapsed);
            assert!(g.threat >= threat + 0.37 && g.threat <= threat + 0.73);
        }
    }

    #[test]
    fn director_scales_spawn_count_speed_and_health() {
        let mut early = quiet();
        let mut late = early.clone();
        late.elapsed = 300.;
        late.threat = late.difficulty();
        early.wave_spawn();
        late.wave_spawn();
        assert!((3..=5).contains(&early.enemies.len()));
        assert!(late.enemies.len() > early.enemies.len());
        assert!(late.spawn_cd < early.spawn_cd);
        assert!(late.enemies[0].hp > early.enemies[0].hp);
        for _ in 0..24 {
            late.wave_spawn()
        }
        assert!((55..=65).contains(&late.enemies.len()));
        for e in late.enemies {
            assert!(e.pos.distance(late.pos) >= 14.99)
        }
    }

    #[test]
    fn discharge_starts_ready_only_in_horde() {
        let mut normal = Game::new(727);
        assert_eq!(normal.charge, 0);
        normal.tick(Input {
            fire: true,
            ..Default::default()
        });
        assert_eq!(normal.kills, 1);
        assert!(normal.headshot);
        let mut horde = Game::horde(727);
        assert_eq!((horde.charge, horde.enemies.len()), (100, 21));
        assert!(horde.blast_dash && horde.refund);
        for _ in 0..33 {
            horde.tick(Input {
                movement: Vec2::Y,
                ..Default::default()
            })
        }
        horde.tick(Input {
            burst: true,
            ..Default::default()
        });
        assert!(horde.events.contains(&Event::Discharge));
        assert_eq!(horde.charge, 0);
        assert!(horde.kills >= 10);
        horde.tick(Input {
            burst: true,
            ..Default::default()
        });
        assert!(!horde.events.contains(&Event::Discharge));
    }

    #[test]
    fn deterministic_under_pressure_and_frozen_on_death() {
        let mut a = Game::new(37);
        let mut b = Game::new(37);
        let mut deaths = 0;
        for i in 0..2700 {
            let input = Input {
                fire: i < 120,
                aim: i < 90,
                ..Default::default()
            };
            a.tick(input);
            b.tick(input);
            assert_eq!(a.events, b.events);
            assert_eq!(a.kills, b.kills);
            assert_eq!(a.hp, b.hp);
            assert_eq!(a.rng, b.rng);
            deaths += u32::from(a.events.contains(&Event::Death));
        }
        assert_eq!(deaths, 1);
        assert_eq!(a.phase, Phase::Dead);
        let elapsed = a.elapsed;
        wait(&mut a, 20);
        assert_eq!(a.elapsed, elapsed);
    }

    #[test]
    fn district_rewards_are_once_per_night() {
        for id in 0..6 {
            let mut g = Game::at(42, id, false);
            let (_, goal, _) = g.bonus();
            g.combo = goal;
            g.movement.grounded = false;
            let hit = Event::Hit {
                pos: g.pos,
                zone: [2, 0, 0, 1, 5, 0][id as usize],
                kill: true,
                head: id == 0,
                damage: 90,
            };
            g.events = vec![if id == 2 { Event::Perfect } else { hit }; goal as usize];
            g.check_challenge();
            g.check_challenge();
            assert_eq!(g.challenge, goal);
            assert_eq!(g.score, 1500);
            g.phase = Phase::Upgrade;
            g.choose(1);
            assert_eq!(g.challenge, 0);
        }
    }
    #[test]
    fn perfect_dodge_slows_enemies_not_the_threat_clock() {
        let mut g = quiet();
        g.spawn(0, g.pos - Vec3::Z);
        g.enemies[0].attack = 0.55;
        g.tick(Input {
            dash: true,
            ..Default::default()
        });
        assert!(g.events.contains(&Event::Perfect));
        wait(&mut g, 24);
        assert_eq!(g.hp, g.max_hp);
        assert!(g.dash_cd > 0. && g.slow > 0.);
        assert!(g.elapsed > 0.4 && g.threat > 1.);
    }

    #[test]
    fn close_shotgun_placement_and_range() {
        let fire = |y: f32, range: f32| {
            let mut g = quiet();
            g.pos = ground(0., 12.);
            g.spawn(0, ground(0.46, 12. - range));
            g.aim = 1.;
            g.pitch = det::atan2(y - 1.6, range);
            g.shoot();
            g.enemies[0]
        };
        let legs = fire(0.28, 3.);
        assert!(legs.hp > 0. && legs.limp > 0.);
        assert!(fire(1., 3.).dead > 0.);
        assert!(fire(1., 22.).hp > 0.);
    }

    #[test]
    fn blood_lily_only_heals_on_head_or_core_kills() {
        let mut g = quiet();
        g.hp = 50.;
        g.blood_lily = true;
        g.leech = 1.;
        fire_at(&mut g, 1.58, 0, true);
        assert_eq!(g.hp, 54.);
        g.damage = 2.;
        fire_at(&mut g, 1.26, 5, true);
        assert_eq!(g.hp, 58.);
        fire_at(&mut g, 1., 0, false);
        assert_eq!(g.hp, 59.);
        for x in -4..=4 {
            g.spawn(0, ground(x as f32, 6.));
        }
        g.radial_damage(g.pos + Vec3::Y, 9., 200., 0.);
        assert_eq!((g.hp, g.kills), (68., 12));
    }

    #[test]
    fn unique_perks_and_charge_limits() {
        let mut g = quiet();
        g.refund = true;
        g.blood_lily = true;
        g.salvage = true;
        g.blast_dash = true;
        g.ammo -= 1;
        fire_at(&mut g, 1.58, 0, true);
        assert_eq!(g.ammo, g.capacity);
        g.charge = 90;
        g.pickups.push(Pickup {
            pos: g.pos,
            health: false,
            life: 2.,
        });
        g.collect();
        assert_eq!(g.charge, 100);
        g.pos = EXIT;
        for _ in 0..48 {
            g.phase = Phase::Exit;
            g.objectives();
            assert!(g.choices.iter().all(|u| !matches!(u.id, 5 | 7 | 8 | 11)));
            let [a, b, c] = g.choices.map(|u| u.id);
            assert!(a != b && b != c && a != c);
        }
    }
}
