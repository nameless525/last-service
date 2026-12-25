//! In-engine casebook. The paused run keeps its own cast and simulation clock.
use crate::{CameraData, Input, Mesh, Mode, Session, Ui, Vec2, Vec3, director::Shot, infected, v};
use std::f32::consts::PI;

struct Record {
    name: &'static str,
    note: &'static str,
    tactic: &'static str,
}
macro_rules! cases {
    ($($name:literal, $note:literal, $tip:literal;)*) => {
        [$(Record{name:$name,note:$note,tactic:$tip},)*]
    }
}
const BOOK: &[Record] = &cases! {
    "WALKER", "Still wearing his ticket punch.", "Break a leg to open a path.";
    "RUNNER", "The faster it gets, the wider the grin.", "Step across its line of attack.";
    "THE BRUTE", "Each footfall shakes the station clock.", "Jump the shock wave. Fire at the core.";
    "SPIDER", "I counted the eyes twice.", "Cover the edge when you climb.";
    "LEAPER", "It landed right where I had been.", "Wait for takeoff, then dodge.";
    "SPITTER", "The rain hissed when it hit the street.", "Step clear of the splash.";
    "SCREAMER", "Two blocks away, every head turned.", "Stop the call before the pack arrives.";
    "BULWARK", "Hands on the inside of the shield.", "Go low or shoot around the plate.";
    "BLOATER", "The skin kept stretching.", "Keep back. Shoot the swollen core.";
    "REAPER", "I saw it first in a shop window.", "Check your flanks before reloading.";
    "WARDEN", "Three marks appeared on the road.", "Cross the line of strikes sideways.";
    "MEDIC", "She kept trying to restart their hearts.", "Take out the healer first.";
    "CRUSHER", "The concrete gave way under its fist.", "Sidestep and fire into the core.";
    "GHOST", "It stood still until I looked away.", "Watch for the blink to your flank.";
    "UNDERTOW", "The tide came from both directions.", "Dodge diagonally across the current.";
    "THE WIDOW", "One petal stuck to the inside of my visor.", "Run until she commits to the leap.";
    "THE DIRECTOR", "The theatre lights followed me outside.", "Clear the ward to deny him healing.";
    "FURNACE", "We heard the pipes knock before it ran.", "Bait a charge into a wall.";
    "RINGMASTER", "One seat stayed empty.", "Follow the gap in the carousel.";
    "HARRIER", "The wingbeats stopped directly overhead.", "Leave the edge as it dives.";
    "MANTIS", "The second cut went through my scarf.", "Keep moving until both slashes pass.";
    "MOURNER", "Someone was crying inside the mask.", "Move again after the blink.";
    "RAM", "The shoulders dropped before the rush.", "Sidestep the rush. Jump the wave.";
    "MATRON", "Three nests opened, one after another.", "Clear the hatchlings or break away.";
    "BELLMAN", "The second toll split the road.", "Cross between the widening rings.";
    "THE HOUND", "Its leash was still dragging behind it.", "Break its pounce with solid cover.";
    "SERAPH", "Its halo left a ring on my visor.", "Look away as the halo closes.";
    "MAW", "Every mouth reached for me at once.", "Sidestep the tongue or duck behind cover.";
    "PROCESSION", "The hands kept time with the screams.", "Sidestep the charge. Jump the wave.";
    "HART", "The antlers waved. Then it smiled.", "Leave the circle before the hands close.";
    "LURE", "She was calling from behind its teeth.", "Sidestep the pull before it bites.";
    "CHOIR", "Every throat held the same note.", "Jump or dodge both sound waves.";
    "HUSH", "Even the ears inside its ears turned.", "Hold your fire while it listens.";
    "MEDUSA", "Faces pressed against the dome.", "Leave the marks or get under a roof.";
    "CROOKED", "She smiled at me from ankle height.", "Jump or sidestep her low rush.";
    "RAT KING", "The mask fell. The rats put it back.", "Jump the swarm or leave its path.";
    "VESPER", "The moth screamed. My shadow smoked.", "Sidestep when its beam locks on.";
    "OSSUARY", "The trail ate through my boots.", "Avoid the acid. Aim for the face.";
    "MUZZLE", "Six hands couldn't hold its jaws shut.", "Wait out the feint. Dodge the pounce.";
    "BISQUE", "Three dolls landed. Then they ticked.", "Leave all three blast zones.";
    "AUNTIE", "She waved until I stopped watching.", "Face her. Reload behind cover.";
    "BROOD", "Every pore had a pair of eyes.", "Shoot the face to stop the hatch.";
    "TENANT", "A second man lives behind his teeth.", "Dash or take cover to break the pull.";
    "PALL", "I saw teeth in the hem.", "Shoot low. Leave the snare circle.";
    "PELT", "The seam ran from ear to ear.", "Change direction after the first hop.";
    "SKIM", "The floor blinked under my feet.", "Jump over the rush.";
    "KNELL", "Five nails. A scream from each.", "Jump or sidestep the five strikes.";
    "SLICKER", "The coat was full of smiling faces.", "Ignore the decoy. Run off the mark.";
    "PORTER", "All four mouths knew my room number.", "Leave the mark before the key drops.";
    "BAGGAGE", "My name was on the bottom case.", "Sidestep as the latches open.";
    "BROCADE", "A hand reached out of the carpet.", "Jump over the rolling bite.";
    "VOYEUR", "The lens had eyelashes.", "Look away or take cover before the flash.";
    "LINEN", "I could hear her crying through the grin.", "A headshot stops her healing the pack.";
    "DRAIN", "The hair wound itself around my ankle.", "Sidestep the hair. Dash to break free.";
    "LULLABY", "Only the pillow had its eyes shut.", "Jump as the springs release.";
    "OPERATOR", "I heard my own voice on all six lines.", "Dodge the first shot, then cross back.";
    "THRESHOLD", "The door followed me down the hall.", "Get behind it before the slam.";
    "HEIR", "The man slept. The chair watched me.", "Move between the rings as they strike.";
};
const INDEX_STEP: f32 = 608. / BOOK.len() as f32;
const PAGE: usize = 12;
const ROW: f32 = 49.;
const PAGES: usize = BOOK.len().div_ceil(PAGE);
const TAB: f32 = 608. / PAGES as f32;

// Pivot and vertical field at the face, in character space. Keeping the
// turntable on this point lets the viewer inspect the hem and long necks.
pub(super) const PORTRAITS: [(Vec3, f32); 22] = [
    (v(1.02, 1.74, 0.), 1.62), // Vesper's wing
    (v(0., 1.33, -1.10), 2.55),
    (v(0., 1.18, -1.16), 1.24),
    (v(0., 0.92, -1.00), 1.56),
    (v(0., 1.74, -0.79), 1.15),
    (v(0., 0.84, -0.87), 1.94),
    (v(0., 1.03, -1.07), 2.06),
    (v(0., 0.34, -1.00), 1.01),
    (v(0., 1.46, -0.28), 1.23),
    (v(0., 0.34, -0.66), 1.32),
    (v(0., 0.71, -0.98), 2.18),
    (v(0.39, 1.86, -0.30), 1.34), // Slicker
    (v(0., 1.98, -0.49), 1.56),   // Porter's four faces
    (v(0., 0.79, -0.49), 1.42),
    (v(0., 0.54, -0.76), 1.66),
    (v(0., 1.55, -0.43), 1.20),
    (v(0., 1.58, -0.54), 1.12),
    (v(0., 0.94, -0.68), 1.59),
    (v(0., 1.04, -0.71), 1.68),
    (v(0., 1.94, -0.08), 1.34),
    (v(-0.36, 1.76, -0.18), 1.32), // Threshold peeks out past the jamb.
    (v(0., 1.47, -0.31), 1.64),
];

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum View {
    #[default]
    Portrait,
    Full,
    Profile,
}

// Footer labels and click targets share the same coordinates in the 1920 x 1080 UI.
const CONTROLS: [(f32, f32, &str, &str); 7] = [
    (104., 155., "ESC", "BACK"),
    (355., 175., "1", "PORTRAIT"),
    (616., 192., "2", "FULL BODY"),
    (899., 156., "3", "PROFILE"),
    (1152., 201., "W / S", "ROTATE"),
    (1462., 110., "A", "PREV"),
    (1698., 115., "D", "NEXT"),
];

#[derive(Clone, Copy, Default)]
pub struct Archive {
    pub open: bool,
    pub index: usize,
    view: View,
    turn: f32,
    hover: Option<&'static str>,
    preview: Option<usize>,
    listing: bool,
    tab: Option<usize>,
    drag: Option<f32>,
}
impl Archive {
    pub fn initial() -> Self {
        let mut out = Self::default();
        let arg = |key: &str| std::env::args().skip_while(|v| v != key).nth(1);
        if crate::has("--capture")
            && crate::has("--guide")
            && let Some(n) = arg("--case").and_then(|v| v.parse::<usize>().ok())
        {
            out.open = true;
            out.index = n.min(BOOK.len() - 1);
            out.view = match arg("--view").as_deref() {
                Some("full") => View::Full,
                Some("profile") => View::Profile,
                _ => View::Portrait,
            };
            out.turn = arg("--turn")
                .and_then(|v| v.parse::<f32>().ok())
                .filter(|v| v.is_finite())
                .unwrap_or_default()
                .to_radians();
        }
        out
    }

    pub fn update(s: &mut Session, i: &Input, lr: i32, mouse: Vec2) -> bool {
        if s.mode != Mode::Brief {
            return false;
        }
        let a = &mut s.archive;
        if !a.open {
            if !i.pressed("6")
                && !(i.pressed("LMB") && mouse.x > 1190. && (955.0..1050.).contains(&mouse.y))
            {
                return false;
            }
            a.open = true;
        } else if !a.navigate(i, lr, mouse) {
            return true;
        }
        s.audio.select(false);
        true
    }

    // A discrete selection plays a cue. Holding a key or turning the model is silent.
    fn navigate(&mut self, i: &Input, lr: i32, mouse: Vec2) -> bool {
        self.hover = CONTROLS.iter().find_map(|&(x, w, key, _)| {
            ((956.0..1046.).contains(&mouse.y) && (x - 34.0..x + w + 34.).contains(&mouse.x))
                .then_some(key)
        });
        let column = (106.0..714.).contains(&mouse.x);
        let header = column && (158.0..218.).contains(&mouse.y);
        if column && (835.0..903.).contains(&mouse.y) {
            self.hover = match mouse.x {
                ..325. => Some("4"),
                425.0..550. => Some("UP"),
                550.0.. => Some("DOWN"),
                _ => None,
            };
        }
        self.tab = (self.listing && header).then_some(((mouse.x - 106.) / TAB) as usize);
        self.preview = if self.listing {
            let row = ((mouse.y - 232.) / ROW).floor();
            (column && (0.0..PAGE as f32).contains(&row))
                .then(|| self.index / PAGE * PAGE + row as usize)
        } else {
            header.then_some(((mouse.x - 106.) / INDEX_STEP) as usize)
        }
        .filter(|&index| index < BOOK.len());
        let click = i.pressed("LMB");
        let pressed = |k| i.pressed(k) || (click && self.hover == Some(k));
        let dir = if click && self.hover == Some("A") {
            -1
        } else if click && self.hover == Some("D") {
            1
        } else {
            lr.signum()
        };
        if i.pressed("6") || i.pressed("TAB") || pressed("ESC") && !self.listing {
            self.open = false;
            self.listing = false;
        } else if pressed("4")
            || self.listing && (pressed("ESC") || i.pressed("ENTER") || i.pressed("SPACE"))
        {
            self.listing = !self.listing;
            self.preview = None;
            self.tab = None;
            self.drag = None;
            return true;
        } else if click && let Some(tab) = self.tab {
            self.index = tab * PAGE;
        } else if pressed("UP") || pressed("DOWN") {
            let delta = if pressed("UP") {
                BOOK.len() - PAGE
            } else {
                PAGE
            };
            self.index = (self.index + delta) % BOOK.len();
        } else if pressed("1") {
            self.view = View::Portrait;
        } else if pressed("2") {
            self.view = View::Full;
        } else if pressed("3") {
            self.view = View::Profile;
        } else if i.pressed("SPACE") || i.pressed("ENTER") {
            self.view = match self.view {
                View::Portrait => View::Full,
                View::Full => View::Profile,
                View::Profile => View::Portrait,
            };
        } else if dir != 0 {
            self.index = (self.index as i32 + dir).rem_euclid(BOOK.len() as i32) as usize;
        } else if click && let Some(index) = self.preview {
            self.index = index;
            self.listing = false;
            self.preview = None;
        } else if click && self.hover == Some("W / S") {
            self.turn += PI * 0.25;
            return true;
        } else {
            if !i.down("LMB") || i.focus_lost {
                self.drag = None;
            } else if click && mouse.x > 725. && mouse.y < 928. {
                self.drag = Some(mouse.x);
            }
            if let Some(x) = &mut self.drag {
                self.turn += (*x - mouse.x) * 0.006;
                *x = mouse.x;
            }
            self.turn += (i32::from(i.down("W")) - i32::from(i.down("S"))) as f32 * 0.036;
            return false;
        }
        self.drag = None;
        self.turn = 0.;
        true
    }

    fn kind(self) -> u8 {
        // Keep capture IDs stable. Case 25 is the bound variant of the Mantis.
        match self.index {
            25 => 20,
            26.. => self.index as u8 - 1,
            index => index as u8,
        }
    }
    pub(super) fn label(index: usize) -> (&'static str, usize) {
        let page = Self {
            index,
            ..Self::default()
        };
        (BOOK[index].name, page.district() as usize)
    }
    fn district(self) -> u8 {
        match self.kind() {
            2 => 0,
            14..=18 => self.kind() - 13,
            11 | 23 | 39 | 40 | 51 | 53 => 3,
            4 | 9 | 13 | 35 | 42 | 49 => 2,
            7 | 10 | 12 | 22 | 36 | 44 | 50 | 56 => 4,
            1 | 5 | 8 | 41 | 46 | 48 | 52 => 1,
            6 | 19 | 38 | 43 | 54 => 5,
            _ => 0,
        }
    }
    fn category(self) -> &'static str {
        match self.index {
            2 | 14..=18 => "DISTRICT BOSS",
            22..=24 => "ELITE",
            26..=35 => "RARE HUNTER",
            36 | 38 | 40 | 44 | 45 | 47 => "STALKER",
            37 | 39 | 41..=43 | 46 => "HEAVY",
            48.. => "VISITOR",
            19..=21 | 25 => "PURSUER",
            _ => "INFECTED",
        }
    }
    fn scale(self) -> f32 {
        if matches!(self.kind(), 2 | 14..=18 | 22..=25) {
            1.68
        } else {
            1.
        }
    }

    #[cfg(test)]
    pub(super) fn study(index: usize) -> infected::Pose {
        let page = Self {
            index,
            ..Self::default()
        };
        infected::Pose {
            kind: page.kind(),
            district: page.district(),
            bound: index == 25,
            distance: 1.1,
            time: 0.6,
            attack: 0.22,
            id: 7,
            ..Default::default()
        }
    }

    // Keep the long train and distant wing tips in front of the casebook's
    // 9.2 m backdrop. Scale lights and camera by the same amount as the mesh.
    fn stage_scale(self) -> f32 {
        match (self.view, self.kind()) {
            // Keep Brocade's train behind its jaws, even when turned toward the lens.
            (View::Portrait, 49) => 0.8,
            (View::Portrait, _) => 1.,
            (_, 2 | 14..=18 | 22..=24) => 0.86,
            (_, 27) => 0.43,
            (_, 25) => 0.60,
            (_, 28..) => 0.70,
            _ => 1.,
        }
    }

    pub fn shot(self, aspect: f32) -> Shot {
        let size = self.scale();
        // Aim height, vertical span at the pivot, eye distance, and elevation.
        // A shifted lens keeps the turntable axis fixed as the window changes.
        let (height, span, d, tilt): (f32, f32, f32, f32) = match (self.view, self.kind()) {
            (View::Portrait, 25) => (2.635, 1.65, 3.65, 0.),
            (View::Portrait, 26) => (1.29, 1.61, 3.62, 0.),
            (View::Portrait, 27) => (1.575, 1.72, 3.75, 0.),
            (View::Portrait, 28) => (2.39, 1.47, 3.90, 0.),
            (View::Portrait, 29) => (0.98, 2.08, 4.80, 0.),
            (View::Portrait, 30) => (2.78, 1.96, 3.90, 0.),
            (View::Portrait, 31) => (1.23, 1.72, 3.94, 0.),
            (View::Portrait, 32) => (1.89, 2.04, 4.36, 0.),
            (View::Portrait, 33) => (0.446, 1.14, 3.19, 0.04),
            (View::Portrait, 34) => (1.985, 1.60, 3.78, 0.),
            (View::Portrait, kind @ 35..) => {
                let (face, span) = PORTRAITS[kind as usize - 35];
                let tilt = match kind {
                    42 => 0.045,
                    44 => 0.37,
                    45 => 0.025,
                    49 => 0.18,
                    52 | 53 | 56 => 0.07,
                    _ => 0.,
                };
                (face.y, span, if kind == 49 { 5.8 } else { 4.15 }, tilt)
            }
            (View::Portrait, 1 | 3) => (1.40, 0.79, 2.31, 0.),
            (View::Portrait, 4 | 9 | 19 | 20) => (1.38, 0.98, 2.31, 0.),
            (View::Portrait, 7) => (1.64, 0.76, 2.06, 0.05),
            (View::Portrait, 11 | 15..=18 | 22..=24) => (1.60 * size, 0.99 * size, 2.14 * size, 0.),
            (View::Portrait, _) => (1.52 * size, 0.87 * size, 2.06 * size, 0.),
            (View::Full, 25) => (1.83, 7.15, 11.2, 0.07),
            (View::Profile, 25) => (1.73, 5.05, 9.6, 0.),
            (View::Full, 26) => (0.94, 5.05, 6.1, 0.24),
            (View::Profile, 26) => (0.91, 3.12, 5.5, 0.05),
            (View::Full, 27) => (0.94, 9.26, 15., 0.43),
            (View::Profile, 27) => (1.02, 9.22, 15., 0.09),
            (_, 28) => (1.73, 5.12, 9.8, 0.07),
            (_, 29) => (1.02, 4.58, 8.7, 0.16),
            (_, 30) => (1.64, 4.89, 9.8, 0.05),
            (_, 31) => (1.06, 3.84, 8.4, 0.08),
            (_, 32) => (1.29, 3.94, 8.9, 0.04),
            (_, 33) => (0.78, 3.58, 7.6, 0.19),
            (_, 34) => (1.21, 5.08, 8.6, 0.11),
            (_, 35) => (1.30, 4.46, 9.2, 0.06),
            (_, 36) => (1.30, 4.82, 9.5, 0.14),
            (_, 37) => (0.88, 3.54, 8.4, 0.11),
            (_, 38) => (0.95, 4.35, 8.7, 0.20),
            (_, 39) => (1.15, 3.47, 8.6, 0.07),
            (_, 40) => (0.86, 2.96, 8.6, 0.21),
            (View::Full, 41) => (0.88, 4.59, 9.2, 0.17),
            (View::Profile, 41) => (0.88, 3.88, 9.2, 0.14),
            (_, 42) => (1.14, 3.84, 8.6, 0.04),
            (_, 43) => (1.12, 3.23, 7.3, 0.055),
            (_, 44) => (0.33, 3.82, 8.2, 0.58),
            (_, 45) => (0.97, 4.62, 9.3, 0.24),
            (_, 46) => (1.20, 3.61, 7.7, 0.06),
            (_, 47) => (1.30, 3.72, 8.2, 0.045),
            (_, 48) => (0.88, 3.94, 8.6, 0.16),
            (View::Full, 49) => (0.50, 5.76, 9.1, 0.39),
            (View::Profile, 49) => (0.56, 5.53, 9.1, 0.08),
            (View::Full, 50) => (1.08, 3.19, 7.7, 0.07),
            (View::Profile, 50) => (0.99, 2.91, 7.7, 0.07),
            (_, 51) => (0.99, 2.93, 7.7, 0.065),
            (View::Full, 52) => (0.66, 3.96, 8.6, 0.18),
            (View::Profile, 52) => (0.72, 3.38, 8.6, 0.14),
            (_, 53) => (0.82, 3.15, 8.3, 0.16),
            (_, 54) => (1.19, 3.38, 8., 0.06),
            (_, 55) => (1.20, 3.39, 8., 0.04),
            (_, 56) => (0.97, 3.12, 8., 0.12),
            (_, 19) => (1.19, 3.68, 4.38, 0.07),
            (_, 14 | 16 | 23) => (1.08 * size, 3.13 * size, 4.38 * size, 0.07),
            (_, 2 | 17 | 18) => (1.19 * size, 3.45 * size, 4.38 * size, 0.07),
            _ => (1.03 * size, 2.94 * size, 4.38 * size, 0.07),
        };
        let scale = self.stage_scale();
        // The oblique pose foreshortens the wings, tongue and tails. Ease
        // back to the wider framing as the player rotates them broadside.
        let oblique = if self.view == View::Full && matches!(self.kind(), 25..=27 | 34) {
            self.turn.cos().max(0.).powi(4)
        } else {
            0.
        };
        let span = span * scale * ((16. / 9.) / aspect).max(1.) * (1. - 0.17 * oblique * oblique);
        let target = Vec3::Y * height * scale;
        let d = d * scale;
        let eye = target + v(0., tilt.sin(), tilt.cos()) * d;
        let mut cam = CameraData::look_at(
            eye,
            target,
            Vec3::Y,
            2. * (span * 0.5 / d).atan(),
            aspect,
            0.045,
        );
        cam.proj.z_axis.x = match (self.view, self.kind()) {
            (View::Full, 25) => -0.375 + 0.09 * oblique,
            (View::Full, 26 | 27) => -0.375,
            (View::Profile, 25) => -0.314,
            (View::Profile, 26..) => -0.428,
            (View::Profile, _) => -0.472,
            _ => -0.405,
        };
        cam.proj.z_axis.y = -0.14;
        Shot {
            cam,
            focus: match (self.view, self.kind()) {
                (View::Portrait, 28) => d - 1.17,
                (View::Portrait, 29) => d - 0.77,
                (View::Portrait, 31 | 34) => d - 0.83,
                (View::Portrait, 32 | 33) => d - 1.02,
                (View::Portrait, 35..) => d - 0.23,
                (View::Portrait, _) => d - 0.34 * size,
                _ => d,
            },
            hud: false,
            black: -1.,
        }
    }

    pub fn draw(self, m: &mut Mesh, cam: &CameraData, t: f32) {
        let inv = cam.view.transpose();
        let scale = self.stage_scale();
        m.clear(
            cam.position / scale,
            inv.x_axis.truncate(),
            inv.y_axis.truncate(),
        );
        m.push(Vec3::ZERO, sapphire_math::Quat::IDENTITY, scale);
        let attack = match (self.view, self.kind()) {
            // The Lure's second face is visible while it inhales.
            (View::Portrait, 29) => 0.4,
            // Hold the luggage just open enough to see the passenger.
            (View::Portrait, 48) => 0.44,
            (View::Full, kind) => {
                // Showcase the Hart's open palms and Lure's fangs on the windup.
                let start = if matches!(kind, 28 | 29) { 1.96 } else { 1.41 };
                ((t.rem_euclid(4.5) - start) * 0.58).clamp(0., 1.)
            }
            _ => 0.,
        };
        let attack = if attack == 1. { 0. } else { attack };
        let yaw = PI
            + self.turn
            + match self.view {
                View::Portrait if self.kind() == 29 => 0.035 * (0.63 * t).sin(),
                View::Portrait => 0.13 * (0.63 * t).sin(),
                View::Full if self.kind() == 27 => 0.84,
                View::Full if self.kind() == 33 => 0.12,
                View::Full if self.kind() == 46 => -0.27,
                View::Full if self.kind() == 49 => 0.74,
                View::Full if matches!(self.kind(), 48 | 52 | 54 | 56) => 0.16,
                View::Full if self.kind() == 55 => -0.24,
                View::Full if matches!(self.kind(), 36 | 37 | 41) => 0.70,
                View::Full if matches!(self.kind(), 35 | 39 | 42 | 45) => 0.15,
                View::Full if self.kind() >= 28 => 0.34,
                View::Full => 0.56,
                View::Profile => PI * 0.5,
            };
        let forward = v(yaw.sin(), 0., -yaw.cos());
        // The Procession turns around the middle of its train. Leave room
        // in front of the Maw for the lash without shrinking its portrait.
        let pos = match (self.view, self.kind()) {
            (View::Full, 27) => forward * 1.53,
            (View::Profile, 27) => forward * 2.03,
            (View::Full, 26) => forward * -0.98,
            (View::Full, 41) => forward * -0.33,
            (View::Full | View::Profile, 49) => forward * 1.38,
            (View::Full, 52) => forward * -0.25,
            (View::Portrait, 28) => (Vec3::Z - forward) * 1.04,
            (View::Portrait, 33) => (Vec3::Z - forward) * 0.86,
            (View::Portrait, kind @ 35..) => {
                let (face, _) = PORTRAITS[kind as usize - 35];
                forward * face.z - forward.cross(Vec3::Y) * face.x
            }
            _ => Vec3::ZERO,
        };
        let size = self.scale();
        let y = if self.kind() >= 35 && self.view == View::Portrait {
            PORTRAITS[self.kind() as usize - 35].0.y
        } else if self.view == View::Portrait {
            cam.position.y
        } else {
            1.22 * size
        };
        m.light(
            v(0.99, y + 0.55, 1.28) * Vec3::new(size, 1., size),
            0xaccadb,
            1.52,
            size * 3.2,
        );
        m.light(v(-1.18, y + 0.11, -0.39), 0xff2418, 4.4, size * 2.68);
        m.light(v(-0.8, y - 0.54, 1.5), 0x80483c, 1.6, 3.);
        if self.kind() >= 25 {
            m.light(v(-0.8, y + 0.37, 1.72), 0xffc8af, 2.9, 3.86);
            m.light(v(1.05, y - 0.42, -0.82), 0xbb302f, 4.4, size * 3.4);
        }
        if self.kind() == 26 && self.view != View::Portrait {
            m.light(pos + v(0.83, 1.15, -1.55), 0xa3cee9, 5.5, 3.25);
            m.light(pos + v(0.21, 0.33, -0.08), 0xbacddd, 5., 1.94);
        }
        if self.kind() == 27 && self.view != View::Portrait {
            m.light(v(2.8, 2.6, 1.4), 0x9dd5f3, 2.8, 6.);
            m.light(v(-2.8, 2.2, 1.2), 0xffd7c5, 2., 4.);
        }
        if matches!(self.kind(), 28 | 30 | 34) && self.view != View::Portrait {
            m.light(v(1.5, 1.4, 0.85), 0x99c5ff, 4.5, 3.4);
            m.light(v(-1.1, 2.92, -1.3), 0xb4d8ff, 3.3, 4.1);
        }
        infected::draw(
            m,
            &infected::Pose {
                kind: self.kind(),
                district: self.district(),
                bound: self.index == 25,
                pos,
                reach: match self.kind() {
                    25 | 26 => forward * 3.34 + Vec3::Y * 0.98,
                    41 => forward * 2.30 + Vec3::Y * 0.91,
                    52 => forward * 2.12 + Vec3::Y * 1.04,
                    _ => Vec3::ZERO,
                },
                time: t,
                id: 7 + self.index as u32 * 41,
                yaw,
                attack,
                distance: 1.,
                ..Default::default()
            },
        );
        m.pop();
    }
    pub fn ui(self, u: &mut Ui) {
        let c = &BOOK[self.index];
        let paper = 0xf4ecdd;
        let accent = 0xefbc62;
        u.rect(0., 0., 725., 1080., 0x03060a, 0.98);
        for i in 0..80 {
            let q = i as f32 / 80.;
            u.rect(
                725. + i as f32 * 5.,
                0.,
                5.,
                1080.,
                0x03060a,
                0.98 * (1. - q) * (1. - q),
            );
        }
        u.spaced(
            106.,
            119.,
            23.,
            if self.listing {
                "FIELD GUIDE     /     CASE INDEX"
            } else {
                "FIELD GUIDE     /     CASE FILES"
            },
            1,
            paper,
            0.88,
            0.,
            2.,
        );
        if self.listing {
            self.index_ui(u, paper, accent);
        } else {
            for j in 0..BOOK.len() {
                let active = j == self.index;
                let hot = self.preview == Some(j);
                let h = if active || hot { 11. } else { 3. };
                u.rect(
                    108. + INDEX_STEP * j as f32,
                    183. - h * 0.5,
                    INDEX_STEP - 4.,
                    h,
                    if active { accent } else { paper },
                    if active || hot { 1. } else { 0.38 },
                );
            }
            if let Some(index) = self.preview.filter(|&j| j != self.index) {
                u.spaced(
                    108.,
                    231.,
                    20.,
                    &format!("{:02}    {}", index + 1, BOOK[index].name),
                    1,
                    paper,
                    0.8,
                    0.,
                    2.,
                );
            }
            u.spaced(108., 342., 24., self.category(), 1, accent, 1., 0., 3.);
            if matches!(self.index, 2 | 14..=18 | 36..) {
                let district = self.district() as usize;
                u.spaced(
                    712.,
                    342.,
                    21.,
                    crate::district::NAMES[district],
                    1,
                    crate::district::COLORS[district],
                    1.,
                    1.,
                    2.,
                );
            }
            let h = if c.name.len() > 10 { 74. } else { 93. };
            u.spaced(104., 444., h, c.name, 2, paper, 1., 0., 0.);
            u.rect(108., 548., 66., 5., 0xc02625, 1.);
            u.text(107., 622., 25., c.note, 1, paper, 0.96, 0.);
            u.text(107., 678., 24., c.tactic, 1, accent, 0.96, 0.);
        }
        let hot = self.hover == Some("4");
        u.rect(107., 831., 605., 2., paper, if hot { 0.64 } else { 0.18 });
        u.spaced(108., 869., 21., "4", 1, accent, 1., 0., 0.);
        u.spaced(
            148.,
            869.,
            21.,
            if self.listing {
                "CASE NOTES"
            } else {
                "CASE INDEX"
            },
            1,
            if hot { accent } else { paper },
            1.,
            0.,
            2.,
        );
        for (x, key, dx, label) in [(442., "UP", 48., "-12"), (575., "DOWN", 86., "+12")] {
            let hot = self.hover == Some(key);
            u.spaced(x, 869., 20., key, 1, accent, 1., 0., 1.);
            u.spaced(
                x + dx,
                869.,
                20.,
                label,
                1,
                if hot { accent } else { paper },
                0.94,
                0.,
                1.,
            );
        }
        u.rect(0., 928., 1920., 152., 0x03060a, 0.91);
        for (x, width, key, desc) in CONTROLS {
            let active = key
                == match self.view {
                    View::Portrait => "1",
                    View::Full => "2",
                    View::Profile => "3",
                };
            let hot = self.hover == Some(key);
            if active || hot {
                u.rect(
                    x - 19.,
                    961.,
                    width + 38.,
                    78.,
                    paper,
                    if hot { 0.13 } else { 0.055 },
                );
                u.rect(
                    x - 19.,
                    1037.,
                    width + 38.,
                    3.,
                    if active { accent } else { paper },
                    0.94,
                );
            }
            u.spaced(x, 999., 23., key, 1, accent, 1., 0., 1.);
            let dx = match key {
                "W / S" => 90.,
                "ESC" => 75.,
                _ => 40.,
            };
            u.spaced(
                x + dx,
                999.,
                23.,
                desc,
                1,
                if active { accent } else { paper },
                if active || hot { 1. } else { 0.87 },
                0.,
                1.,
            );
        }
        u.spaced(
            712.,
            119.,
            23.,
            &format!("{:02}  /  {:02}", self.index + 1, BOOK.len()),
            1,
            paper,
            0.9,
            1.,
            2.,
        );
    }

    fn index_ui(self, u: &mut Ui, paper: u32, accent: u32) {
        let page = self.index / PAGE;
        for j in 0..PAGES {
            let x = 106. + TAB * j as f32;
            let active = j == page;
            let hot = self.tab == Some(j);
            let color = if active { accent } else { paper };
            if active || hot {
                u.rect(x, 158., TAB - 4., 59., color, if hot { 0.15 } else { 0.07 });
            }
            u.rect(
                x,
                214.,
                TAB - 4.,
                3.,
                color,
                if active || hot { 1. } else { 0.24 },
            );
            u.spaced(
                x + TAB * 0.5,
                186.,
                21.,
                &format!(
                    "{:02} - {:02}",
                    j * PAGE + 1,
                    ((j + 1) * PAGE).min(BOOK.len())
                ),
                1,
                color,
                if active || hot { 1. } else { 0.75 },
                0.5,
                1.,
            );
        }
        for row in 0..PAGE.min(BOOK.len() - page * PAGE) {
            let index = page * PAGE + row;
            let y = 232. + ROW * (row as f32 + 0.5);
            let active = self.index == index;
            let hot = self.preview == Some(index);
            if active || hot {
                u.rect(
                    106.,
                    y - 23.,
                    606.,
                    46.,
                    paper,
                    if hot { 0.13 } else { 0.055 },
                );
                u.rect(
                    106.,
                    y - 23.,
                    4.,
                    46.,
                    if active { accent } else { paper },
                    1.,
                );
            }
            let color = if active { accent } else { paper };
            u.text(
                126.,
                y,
                20.,
                &format!("{:02}", index + 1),
                1,
                color,
                0.75,
                0.,
            );
            u.spaced(183., y, 22., BOOK[index].name, 1, color, 1., 0., 1.5);
            let file = Self { index, ..self };
            let (detail, tint) = if index >= 36 {
                let district = file.district() as usize;
                (
                    crate::district::NAMES[district],
                    crate::district::COLORS[district],
                )
            } else {
                (file.category(), paper)
            };
            u.spaced(
                695.,
                y,
                17.,
                detail,
                1,
                tint,
                if active || hot { 1. } else { 0.72 },
                1.,
                1.,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn case_ids_are_unique_and_keep_the_bound_hound() {
        let mut ids = std::collections::HashSet::new();
        for index in 0..BOOK.len() {
            let page = Archive {
                index,
                ..Archive::default()
            };
            assert!(ids.insert((page.kind(), index == 25)));
        }
        assert!(ids.contains(&(20, true)));
        assert_eq!(BOOK.len(), 36 + PORTRAITS.len());
        assert!((0..57).all(|id| ids.contains(&(id, false))));
        let mut roster = std::collections::HashSet::new();
        for index in 36..48 {
            let page = Archive {
                index,
                ..Archive::default()
            };
            assert!(roster.insert((page.district(), page.category())));
        }
        for district in 0..6 {
            assert!(roster.contains(&(district, "STALKER")));
            assert!(roster.contains(&(district, "HEAVY")));
        }
        for (i, district) in [0, 1, 2, 4, 3, 1, 3, 5, 0, 4].into_iter().enumerate() {
            let file = Archive {
                index: 48 + i,
                ..Default::default()
            };
            assert_eq!(file.category(), "VISITOR");
            assert_eq!(file.district(), district);
        }
    }

    #[test]
    fn index_can_open_every_file_by_name() {
        let mut page = Archive {
            open: true,
            ..Archive::default()
        };
        let tap = |key: &str| Input::replay(&format!("1,{key}")).pop().unwrap();
        let click = |page: &mut Archive, x, y| page.navigate(&tap("F"), 0, Vec2::new(x, y));
        for index in 0..BOOK.len() {
            assert!(page.navigate(&tap("4"), 0, Vec2::ZERO));
            assert!(page.listing);
            let x = 106. + TAB * ((index / PAGE) as f32 + 0.5);
            assert!(click(&mut page, x, 183.));
            assert_eq!(page.index, index / PAGE * PAGE);
            let mut ui = Ui::default();
            page.ui(&mut ui);
            assert!(
                ui.vertices
                    .iter()
                    .all(|v| v.pos[0].abs() <= 1.0001 && v.pos[1].abs() <= 1.0001)
            );
            let y = 232. + ROW * ((index % PAGE) as f32 + 0.5);
            assert!(click(&mut page, 208., y));
            assert!(!page.listing);
            assert_eq!(page.index, index);
        }
        assert!(click(&mut page, 120., 870.));
        assert!(page.listing);
        assert!(!click(&mut page, 208., 232. + ROW * 11.5));
        assert_eq!(page.index, BOOK.len() - 1);
        assert!(page.listing && page.preview.is_none());
        assert!(click(&mut page, 600., 870.));
        assert_eq!(page.index, PAGE - 1);
        assert!(click(&mut page, 490., 870.));
        assert_eq!(page.index, BOOK.len() - 1);
        assert!(page.navigate(&tap("J"), 0, Vec2::ZERO));
        assert!(!page.listing && page.open);
    }

    #[test]
    fn case_controls_work_with_keys_and_pointer() {
        let mut page = Archive {
            open: true,
            ..Archive::default()
        };
        let tap = |key: &str| Input::replay(&format!("1,{key}")).pop().unwrap();
        let click = |page: &mut Archive, x, y| page.navigate(&tap("F"), 0, Vec2::new(x, y));
        assert!(page.navigate(&tap("A"), -1, Vec2::ZERO));
        assert_eq!(page.index, BOOK.len() - 1);
        assert!(click(&mut page, 1750., 1000.));
        assert_eq!(page.index, 0);
        for index in 0..BOOK.len() {
            let x = 106. + (index as f32 + 0.5) * INDEX_STEP;
            assert!(click(&mut page, x, 180.));
            assert_eq!(page.index, index);
        }
        assert!(page.navigate(&tap("2"), 0, Vec2::ZERO));
        assert_eq!(page.view, View::Full);
        assert!(click(&mut page, 978., 1000.));
        assert_eq!(page.view, View::Profile);
        let held = Input::replay("2,F");
        page.navigate(&held[0], 0, Vec2::new(1500., 400.));
        page.navigate(&held[1], 0, Vec2::new(1280., 400.));
        assert!(page.turn > 0.);
        assert!(page.navigate(&tap("J"), 0, Vec2::ZERO));
        assert_eq!(page.view, View::Portrait);
        assert_eq!(page.turn, 0.);
        assert!(click(&mut page, 190., 1000.));
        assert!(!page.open);
    }

    #[test]
    fn all_models_stay_above_the_controls_during_rotation_and_attacks() {
        let mut mesh = Mesh::default();
        for index in 0..BOOK.len() {
            for view in [View::Full, View::Profile] {
                for step in 0..8 {
                    let page = Archive {
                        index,
                        view,
                        turn: step as f32 * PI * 0.25,
                        ..Archive::default()
                    };
                    let shot = page.shot(16. / 9.);
                    let vp = shot.cam.proj * shot.cam.view;
                    for t in [0., 2.35, 2.65, 3.19] {
                        page.draw(&mut mesh, &shot.cam, t);
                        for vertex in mesh.vertices.iter().chain(&mesh.trans) {
                            let p = Vec3::from_array(vertex.pos);
                            let q = vp.project_point3(p);
                            assert!(
                                (-0.245..1.).contains(&q.x)
                                    && (-0.718..1.).contains(&q.y)
                                    && p.distance(shot.cam.position) < 9.2,
                                "case {index} {view:?}, turn {step}, time {t}, projected {q:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_view_covers_all_case_files() {
        let mut mesh = Mesh::default();
        for index in 0..BOOK.len() {
            for view in [View::Portrait, View::Full, View::Profile] {
                let page = Archive {
                    index,
                    view,
                    open: true,
                    ..Archive::default()
                };
                let shot = page.shot(16. / 9.);
                page.draw(&mut mesh, &shot.cam, 1.84);
                assert!(shot.focus > 0. && !shot.hud);
                assert!(!mesh.vertices.is_empty());
                assert!(
                    mesh.vertices
                        .iter()
                        .chain(&mesh.trans)
                        .all(|v| Vec3::from_array(v.pos).is_finite())
                );
                let mut ui = Ui::default();
                page.ui(&mut ui);
                assert!(
                    ui.vertices
                        .iter()
                        .all(|v| v.pos[0].abs() <= 1.0001 && v.pos[1].abs() <= 1.0001)
                );
            }
        }
    }
}
