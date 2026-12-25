#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

// Explorer launches a GUI executable without a console. Diagnostics can also
// go to a file for unattended tests, including panics in SDL callbacks.
macro_rules! report {
    ($($arg:tt)*) => {
        crate::diagnostic(format_args!($($arg)*))
    };
}

mod aftermath;
mod archive;
mod armory;
mod audio;
mod bounty;
mod defense;
mod director;
mod dispatch;
mod district;
mod districts;
mod effects;
mod encounters;
mod export;
mod font;
mod gait;
mod game;
mod geo;
mod haunt;
mod hero;
mod horde;
mod host;
mod hud;
mod incidents;
mod infected;
mod intercept;
mod landmarks;
mod menu;
mod motion;
mod presentation;
mod ragdoll;
mod relic;
mod render;
mod scene;
#[cfg(test)]
mod sculpt;
mod station;
mod story;
mod street;
mod terrain;
#[cfg(any(test, debug_assertions))]
mod trials;
mod ui;
mod wither;
use game::{Game, Phase};
use geo::{Mesh, v};
use host::Input;
use sapphire_math::{Vec2, Vec3};
use sapphire_render::CameraData;
use sapphire_rhi::{GpuContext, wgpu};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};
use ui::Ui;

static LOG: OnceLock<fs::File> = OnceLock::new();

fn diagnostic(message: std::fmt::Arguments<'_>) {
    let _ = writeln!(std::io::stderr(), "{message}");
    if let Some(mut file) = LOG.get() {
        let _ = writeln!(file, "{message}");
    }
}

fn asset_directory(bin: &Path) -> PathBuf {
    if bin.ends_with("Contents/MacOS") {
        return bin.parent().unwrap().join("Resources/assets");
    }
    let adjacent = bin.join("assets");
    // Only fall back to the checkout during development. An installation
    // missing assets should fail its smoke test even on the build machine.
    if !adjacent.is_dir() && (cfg!(test) || bin.ends_with("debug") || bin.ends_with("release")) {
        return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets");
    }
    adjacent
}

pub fn asset(s: &str) -> PathBuf {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let exe = env::current_exe().expect("game executable location");
        asset_directory(exe.parent().expect("game directory"))
    })
    .join(s)
}

fn report_adapter(gpu: &GpuContext) {
    let adapter = &gpu.caps().adapter;
    report!(
        "Renderer {:?} / {} ({:?})",
        adapter.backend,
        adapter.name,
        adapter.device_type
    );
    report!("Assets {}", asset("").display());
}
fn has(k: &str) -> bool {
    env::args().any(|s| s == k)
}
fn main() {
    if let Some(path) = env::var_os("LAST_SERVICE_LOG") {
        let file = fs::File::create(path).expect("open LAST_SERVICE_LOG");
        LOG.set(file).unwrap();
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            report!("{info}");
            previous(info);
        }));
    }
    if has("--smoke") {
        if let Err(error) = audio::verify_assets() {
            report!("Audio validation failed: {error:#}");
            std::process::exit(1);
        }
    }
    if has("--capture") {
        export::run()
    } else {
        host::run()
    }
}
fn today() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86400
}
fn seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Title,
    Brief,
    Intro,
    Play,
    Boss,
    Depart,
    Pause,
    Upgrade,
    Death,
    Film,
}
struct Session {
    #[cfg(debug_assertions)]
    exercise: Option<trials::Runner>,
    renderer: render::Renderer,
    scene: Mesh,
    ui: Ui,
    audio: audio::Audio,
    game: Game,
    effects: effects::Effects,
    mode: Mode,
    frame: u32,
    age: u32,
    choice: usize,
    last_cursor: Vec2,
    mute: bool,
    quit: bool,
    best: u32,
    record: Option<PathBuf>,
    opened: f32,
    sen: f32,
    prev: Mode,
    flash: bool,
    daily: bool,
    day: u64,
    daily_best: u32,
    horde_best: u32,
    district: u8,
    world: Option<(u64, u8)>,
    log_open: bool,
    show_map: bool,
    guide_page: usize,
    menu_state: menu::State,
    archive: archive::Archive,
    jump_lock: bool,
}
impl Session {
    fn new(gpu: &GpuContext, format: wgpu::TextureFormat) -> Self {
        let capture = has("--capture");
        let number = |key: &str| {
            env::args()
                .skip_while(|s| s != key)
                .nth(1)
                .and_then(|s| s.parse::<u64>().ok())
        };
        let record = (!capture && !has("--smoke"))
            .then(|| {
                sapphire_platform::user_dir(&sapphire_platform::AppMetadata {
                    name: "Last Service",
                    organization: "Sapphire",
                    identifier: "dev.sapphire.lastservice",
                    version: env!("CARGO_PKG_VERSION"),
                })
                .ok()
            })
            .flatten()
            .map(|d| d.join("record"));
        let best = record
            .as_ref()
            .and_then(|p| fs::read_to_string(p).ok()?.trim().parse().ok())
            .unwrap_or(0);
        let mode = if capture && has("--upgrade") {
            Mode::Upgrade
        } else if capture && has("--death") {
            Mode::Death
        } else if capture && (has("--signal-log") || has("--pause")) {
            Mode::Pause
        } else if capture && has("--departure") {
            Mode::Depart
        } else if capture && has("--guide") {
            Mode::Brief
        } else if has("--play") {
            Mode::Play
        } else if has("--intro") {
            Mode::Intro
        } else if has("--title") {
            Mode::Title
        } else if capture {
            Mode::Film
        } else {
            Mode::Title
        };
        let day = today();
        let horde_best = record
            .as_ref()
            .and_then(|p| {
                fs::read_to_string(p.with_file_name("horde"))
                    .ok()?
                    .trim()
                    .parse()
                    .ok()
            })
            .unwrap_or(0);
        let daily_best = record
            .as_ref()
            .and_then(|p| {
                let text = fs::read_to_string(p.with_file_name("daily")).ok()?;
                let (which, score) = text.split_once(' ')?;
                if which.parse::<u64>().ok()? == day {
                    score.parse().ok()
                } else {
                    None
                }
            })
            .unwrap_or(0);
        let district = env::args()
            .skip_while(|s| s != "--district")
            .nth(1)
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or_default()
            % 6;
        let mut s = Self {
            #[cfg(debug_assertions)]
            exercise: (capture && mode == Mode::Play && has("--exercise")).then(|| {
                if has("--hunt") {
                    trials::Runner::hunt()
                } else if has("--rescue") {
                    trials::Runner::rescue()
                } else {
                    trials::Runner::default()
                }
            }),
            district,
            world: None,
            log_open: capture && has("--signal-log"),
            show_map: has("--map"),
            menu_state: Default::default(),
            archive: archive::Archive::initial(),
            guide_page: number("--page").unwrap_or(u64::from(has("--codex"))).min(7) as usize,
            jump_lock: false,
            daily: false,
            day,
            daily_best,
            horde_best,
            renderer: render::Renderer::new(gpu, format, &Mesh::default()),
            scene: Mesh::default(),
            ui: Ui::default(),
            audio: audio::Audio::new(capture || has("--silent")),
            game: Game::at(
                if capture {
                    number("--seed").unwrap_or(727)
                } else {
                    seed()
                },
                district,
                mode == Mode::Play && has("--horde"),
            ),
            effects: effects::Effects::default(),
            mode,
            frame: 0,
            age: 0,
            choice: 0,
            last_cursor: Vec2::ZERO,
            mute: false,
            quit: false,
            best,
            record,
            opened: 0.,
            sen: 1.,
            prev: Mode::Title,
            flash: true,
        };
        s.game.first_person = mode != Mode::Film && !has("--third-person");
        if capture && mode == Mode::Depart {
            s.game.night = number("--departure").unwrap_or(6).clamp(1, 99) as u32;
            story::reset(&mut s.game);
            s.game.phase = Phase::Upgrade;
            s.game.pos = game::EXIT;
            s.game.enemies.clear();
            s.opened = 1.;
        }
        if mode == Mode::Film {
            director::stage(&mut s.game, 0);
        }
        s
    }
    fn capture_mouse(&self) -> bool {
        matches!(
            self.mode,
            Mode::Play | Mode::Boss | Mode::Intro | Mode::Depart
        )
    }
    fn quit(&self) -> bool {
        self.quit
    }
    fn enter(&mut self, m: Mode) {
        if self.mode == Mode::Intro {
            self.game.time = 0.;
        }
        if m == Mode::Title && self.day != today() {
            self.day = today();
            self.daily_best = 0;
        }
        if m == Mode::Brief {
            self.guide_page = 0;
        }
        if m == Mode::Play {
            self.jump_lock = true;
            self.show_map = false;
        }
        self.prev = self.mode;
        self.mode = m;
        self.age = 0;
        self.choice = 0;
        if m == Mode::Play {
            self.game.events.clear();
        }
    }
    fn save(&mut self) {
        if self.game.horde {
            if self.game.score > self.horde_best {
                self.horde_best = self.game.score;
                if let Some(path) = &self.record {
                    let _ = fs::write(path.with_file_name("horde"), self.horde_best.to_string());
                }
            }
            return;
        }
        if self.daily && self.game.score > self.daily_best {
            self.daily_best = self.game.score;
            if let Some(path) = &self.record {
                let _ = fs::write(
                    path.with_file_name("daily"),
                    format!("{} {}", self.day, self.daily_best),
                );
            }
        }
        if !self.daily && self.game.score > self.best {
            self.best = self.game.score;
            if let Some(path) = &self.record {
                if let Some(p) = path.parent() {
                    let _ = fs::create_dir_all(p);
                }
                let _ = fs::write(path, self.best.to_string());
            }
        }
    }
    fn start(&mut self, intro: bool) {
        let horde = if self.mode == Mode::Title {
            self.choice == 2
        } else {
            self.game.horde
        };
        if self.mode == Mode::Title {
            self.daily = self.choice == 1;
            if self.day != today() {
                self.day = today();
                self.daily_best = 0;
            }
        }
        let run_seed = if self.daily {
            self.day ^ 0xf09cde1273
        } else if has("--smoke") {
            727
        } else {
            seed()
        };
        let id = if self.daily {
            (self.day % 6) as u8
        } else {
            self.district
        };
        let first_person = self.game.first_person;
        self.game = match (id, horde) {
            (0, false) => Game::new(run_seed),
            (0, true) => Game::horde(run_seed),
            _ => Game::at(run_seed, id, horde),
        };
        self.game.first_person = first_person;
        if self.daily {
            self.game.variant = 1 + (self.day % 2) as u32;
            self.game.reserve = 10;
            self.game.spawn_cd = 1.25;
        }
        self.effects = Default::default();
        self.opened = 0.;
        self.enter(if intro && !horde {
            Mode::Intro
        } else {
            Mode::Play
        });
    }
    fn tick(&mut self, i: &Input) {
        self.frame += 1;
        self.age += 1;
        if i.pressed("M") {
            self.mute = !self.mute
        }
        let mut active = false;
        let skip = i.pressed("SPACE") || i.pressed("ENTER") || i.pressed("ESC") || i.pressed("LMB");
        match self.mode {
            Mode::Play => {
                if i.pressed("C") && !i.focus_lost {
                    self.game.first_person = !self.game.first_person;
                }
                self.show_map = i.down("TAB") || has("--map");
                if !i.down("SPACE") {
                    self.jump_lock = false;
                }
                if i.focus_lost || i.pressed("ESC") {
                    self.enter(Mode::Pause)
                } else {
                    let a = |k: &str| i.down(k) as u8 as f32;
                    let look = (Vec2::new(i.dx, -i.dy) * 0.00265 * self.sen
                        + Vec2::new(a("RIGHT") - a("LEFT"), a("UP") - a("DOWN")) * 0.037)
                        * (1.
                            - (if self.game.weapon_id() == 3 {
                                0.73
                            } else {
                                0.42
                            }) * self.game.aim);
                    let pad = game::Input {
                        movement: Vec2::new(a("D") - a("A"), a("W") - a("S")),
                        look,
                        fire: i.down("LMB") || i.pressed("LMB") || i.down("F") || i.pressed("F"),
                        aim: i.down("RMB") || i.down("E"),
                        jump: !self.jump_lock && (i.down("SPACE") || i.pressed("SPACE")),
                        dash: i.pressed("SHIFT"),
                        reload: i.pressed("R"),
                        swap: i.pressed("Q"),
                        select: ["1", "2", "3", "4", "5", "6"]
                            .iter()
                            .position(|k| i.pressed(k))
                            .map_or(0, |k| k as u8 + 1),
                        burst: i.pressed("X"),
                    };
                    #[cfg(debug_assertions)]
                    let pad = if let Some(exercise) = self.exercise.as_mut() {
                        exercise.controller(&self.game, self.frame - 1, 0.92)
                    } else {
                        pad
                    };
                    self.game.haunt.reduced = !self.flash;
                    self.game.tick(pad);
                    active = true;
                    if self.game.phase == Phase::Exit {
                        self.opened = (self.opened + 0.021).min(1.)
                    }
                    if self
                        .game
                        .events
                        .iter()
                        .any(|x| matches!(x, game::Event::Boss { .. }))
                    {
                        self.enter(Mode::Boss)
                    }
                    if self.game.phase == Phase::Dead {
                        self.save();
                        self.enter(Mode::Death)
                    }
                    if self.game.phase == Phase::Upgrade {
                        self.opened = 1.;
                        self.save();
                        self.enter(Mode::Depart)
                    }
                }
            }
            Mode::Film => {
                director::tick(&mut self.game, &mut self.effects, self.frame);
                active = true;
            }
            Mode::Intro | Mode::Boss | Mode::Depart => {
                self.game.events.clear();
                self.game.time += game::DT;
                self.effects.tick(&self.game);
                let end = story::duration(self.mode, &self.game);
                if !skip && !i.focus_lost {
                    self.audio.picture(self.mode, self.game.night, self.age);
                }
                if i.focus_lost && self.mode != Mode::Depart {
                    self.enter(Mode::Pause)
                } else if self.age >= end || skip {
                    self.enter(if self.mode == Mode::Depart {
                        Mode::Upgrade
                    } else {
                        Mode::Play
                    })
                }
            }
            _ => {
                let prev = (
                    self.mode,
                    self.choice,
                    self.sen,
                    self.district,
                    self.guide_page,
                );
                menu::tick(self, i);
                if prev
                    != (
                        self.mode,
                        self.choice,
                        self.sen,
                        self.district,
                        self.guide_page,
                    )
                    && !self.mute
                {
                    self.audio.select(self.mode != prev.0)
                }
            }
        }
        if active {
            self.effects.tick(&self.game)
        }
        self.audio.tick(
            (active && (self.mode != Mode::Film || self.frame < 3180)).then_some(&self.game),
            if self.mute { 0. } else { 0.84 },
            matches!(
                self.mode,
                Mode::Play | Mode::Boss | Mode::Film | Mode::Death | Mode::Upgrade
            ),
        );
    }
    fn render(&mut self, gpu: &GpuContext, output: &wgpu::TextureView, w: u32, h: u32) {
        self.render_at(gpu, output, w, h, 0.);
    }
    fn render_at(
        &mut self,
        gpu: &GpuContext,
        output: &wgpu::TextureView,
        w: u32,
        h: u32,
        offset: f32,
    ) {
        let f = (self.frame as f32 + offset) / 60.;
        let a = (self.age as f32 + offset) / 60.;
        let g = &self.game;
        let aspect = w as f32 / h.max(1) as f32;
        let inspecting = self.mode == Mode::Brief && self.archive.open;
        let shot = if inspecting {
            self.archive.shot(aspect)
        } else {
            director::shot(self.mode, g, a, aspect)
        };
        let title = self.mode == Mode::Title
            || self.mode == Mode::Brief && self.prev == Mode::Title && !inspecting;
        let time = if self.mode == Mode::Film {
            f
        } else if self.mode == Mode::Intro {
            a
        } else {
            f + 2.
        };
        if !title {
            let key = (g.map.seed, g.map.id);
            if self.world != Some(key) {
                self.renderer.replace_world(gpu, &scene::build(&g.map));
                self.world = Some(key);
            }
            if inspecting {
                self.archive.draw(&mut self.scene, &shot.cam, time);
            } else if matches!(self.mode, Mode::Intro | Mode::Depart) {
                story::stage(&mut self.scene, &shot.cam, self.mode, g, a);
            } else {
                scene::draw(
                    &mut self.scene,
                    g,
                    &self.effects,
                    &shot.cam,
                    time,
                    if self.mode == Mode::Film {
                        director::gate(f)
                    } else {
                        self.opened
                    },
                );
            }
            if self.mode == Mode::Film {
                director::light(&mut self.scene, g, self.frame);
            } else if matches!(
                self.mode,
                Mode::Play | Mode::Boss | Mode::Pause | Mode::Death | Mode::Upgrade
            ) {
                dispatch::draw(&mut self.scene, g);
                intercept::draw(&mut self.scene, g);
                haunt::draw(&mut self.scene, g, &shot.cam);
            }
        }
        self.ui.vertices.clear();
        if shot.hud {
            hud::draw(&mut self.ui, g, shot.cam.proj * shot.cam.view);
            incidents::hud(&mut self.ui, g);
            if self.show_map {
                hud::map(&mut self.ui, g);
            }
            intercept::hud(
                &mut self.ui,
                g,
                shot.cam.proj * shot.cam.view,
                self.show_map,
            );
        }
        if self.mode == Mode::Pause && self.log_open {
            story::log(&mut self.ui, &self.game);
        } else {
            menu::draw(self);
            if self.mode != Mode::Play || !self.show_map {
                story::draw(&mut self.ui, &self.game, self.mode, f, a);
            }
        }
        let g = &self.game;
        self.renderer.draw(
            gpu,
            output,
            w,
            h,
            &self.scene,
            &self.ui,
            &shot.cam,
            time,
            shot.focus,
            [
                if inspecting { 0. } else { g.hurt },
                if g.slow > 0. && !inspecting { 0.68 } else { 0. },
                if self.flash && !inspecting {
                    g.recoil * 0.15
                } else {
                    0.
                },
                if title { 1. } else { 0. },
            ],
            [
                if g.phase == Phase::Boss {
                    0.95
                } else {
                    g.variant as f32 * 0.24
                },
                if matches!(self.mode, Mode::Intro | Mode::Depart)
                    && story::indoors(self.mode, g, a)
                {
                    0.
                } else if g.variant == 2 {
                    1.45
                } else {
                    0.84
                },
                shot.black,
                1.03,
            ],
            g.map.id,
            render::Params {
                terror: if inspecting { 0.36 } else { g.terror },
                torch: (shot.hud || self.mode == Mode::Film && g.first_person) && !title,
                first_person: g.first_person,
                flashes: self.flash,
            },
        );
    }
}
