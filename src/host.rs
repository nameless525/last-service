//! Desktop window, input and the 60 Hz simulation loop.
use std::collections::HashSet;
use std::num::NonZeroU32;
use std::time::Duration;

use sapphire_math::Vec2;
use sapphire_platform::{
    App, AppControl, AppInitError, AppMetadata, Event, MouseButton, Platform, RunOptions, Scancode,
    Size, Window, WindowDesc, WindowEvent,
};
use sapphire_rhi::{
    GpuContext, GpuContextDesc, GpuInstance, PresentPolicy, RenderSurface, SkipReason,
    SurfaceAcquire, SurfaceTarget,
};
use sapphire_time::{FixedStepDriver, RealClock, TICK_HZ};

use crate::Session;

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
enum Button {
    Key(Scancode),
    Mouse(MouseButton),
}

const OPENING_AIM: [(f32, f32); 6] = [
    (39., 2.),
    (32., 14.),
    (27., 1.),
    (35., 2.),
    (32., 1.),
    (49., 22.),
];

fn active(buttons: &HashSet<Button>, name: &str) -> bool {
    use Button::{Key, Mouse};
    let button = match name.as_bytes() {
        [c @ b'A'..=b'Z'] => Key(Scancode(Scancode::A.0 + u16::from(c - b'A'))),
        [c @ b'1'..=b'9'] => Key(Scancode(Scancode::DIGIT_1.0 + u16::from(c - b'1'))),
        b"0" => Key(Scancode::DIGIT_0),
        b"SPACE" => Key(Scancode::SPACE),
        b"SHIFT" => {
            return buttons.contains(&Key(Scancode::LEFT_SHIFT))
                || buttons.contains(&Key(Scancode::RIGHT_SHIFT));
        }
        b"ESC" => Key(Scancode::ESCAPE),
        b"ENTER" => Key(Scancode::RETURN),
        b"TAB" => Key(Scancode::TAB),
        b"UP" => Key(Scancode::UP),
        b"DOWN" => Key(Scancode::DOWN),
        b"LEFT" => Key(Scancode::LEFT),
        b"RIGHT" => Key(Scancode::RIGHT),
        b"LMB" => Mouse(MouseButton::Left),
        b"RMB" => Mouse(MouseButton::Right),
        _ => return false,
    };
    buttons.contains(&button)
}

#[derive(Default, Clone)]
pub struct Input {
    held: HashSet<Button>,
    presses: HashSet<Button>,
    /// Relative motion accumulated since the last simulation tick, positive right and down.
    pub dx: f32,
    pub dy: f32,
    /// Normalized window coordinates, with the origin in the upper left.
    pub mouse: Vec2,
    pub focus_lost: bool,
}

impl Input {
    /// A deterministic stream of real bindings for headless gameplay checks.
    pub fn replay(line: &str) -> Vec<Self> {
        let mut inputs = Vec::new();
        let mut prev = Self::default();
        for segment in line.split(';').filter(|s| !s.is_empty()) {
            let mut fields = segment.split(',');
            let n = fields
                .next()
                .unwrap()
                .parse::<usize>()
                .expect("input duration");
            let mut held = HashSet::new();
            for c in fields.next().unwrap_or_default().bytes() {
                let b = match c {
                    b'J' => Button::Key(Scancode::SPACE),
                    b'L' => Button::Key(Scancode::LEFT_SHIFT),
                    b'T' => Button::Key(Scancode::TAB),
                    b'F' => Button::Mouse(MouseButton::Left),
                    b'E' => Button::Mouse(MouseButton::Right),
                    b'A'..=b'Z' => Button::Key(Scancode(Scancode::A.0 + u16::from(c - b'A'))),
                    b'1'..=b'6' => Button::Key(Scancode(Scancode::DIGIT_1.0 + u16::from(c - b'1'))),
                    _ => panic!("unknown binding"),
                };
                held.insert(b);
            }
            let mut axis = || {
                fields
                    .next()
                    .unwrap_or("0")
                    .parse::<f32>()
                    .expect("mouse delta")
                    / n.max(1) as f32
            };
            let (dx, dy) = (axis(), axis());
            for _ in 0..n {
                let presses = held.difference(&prev.held).copied().collect();
                prev = Self {
                    held: held.clone(),
                    presses,
                    dx,
                    dy,
                    ..Self::default()
                };
                inputs.push(prev.clone());
            }
        }
        inputs
    }

    pub fn down(&self, key: &str) -> bool {
        active(&self.held, key)
    }

    pub fn pressed(&self, key: &str) -> bool {
        active(&self.presses, key)
    }

    fn button(&mut self, button: Button, down: bool) {
        if down {
            if self.held.insert(button) {
                self.presses.insert(button);
            }
        } else {
            self.held.remove(&button);
        }
    }

    fn pointer(&mut self, x: f32, y: f32, size: Size) {
        if size.width > 0 && size.height > 0 {
            self.mouse = Vec2::new(x / size.width as f32, y / size.height as f32)
                .clamp(Vec2::ZERO, Vec2::ONE);
        }
    }

    // A frame can contain zero or several ticks. Never discard a tap before the
    // first tick, or replay motion or a press in subsequent catch-up ticks.
    fn finish_tick(&mut self) {
        self.presses.clear();
        self.dx = 0.;
        self.dy = 0.;
        self.focus_lost = false;
    }
}

fn new_surface(window: &Window, instance: &GpuInstance) -> Result<RenderSurface, AppInitError> {
    let handle = window.surface_handle()?;
    let target = match handle.metal_layer() {
        Some(layer) => SurfaceTarget::CoreAnimationLayer(layer),
        None => SurfaceTarget::Raw {
            window: handle.raw_window_handle()?,
            display: handle.raw_display_handle()?,
        },
    };
    // SAFETY: The platform callback is on the main thread. The guard owns this
    // exact window and layer, and the app drops its surface before SDL exits.
    Ok(unsafe { RenderSurface::new(instance, target, handle)? })
}

struct Host {
    session: Session,
    surface: RenderSurface,
    gpu: GpuContext,
    window: Window,
    clock: RealClock,
    steps: FixedStepDriver,
    poses: crate::presentation::History,
    input: Input,
    captured: bool,
    minimized: bool,
    smoke: bool,
    controls: bool,
    horde_check: bool,
    tested_movement: [bool; 3],
    tested_view: [bool; 2],
    frames: u64,
}

impl Host {
    fn open(platform: &mut Platform) -> Result<Self, AppInitError> {
        let smoke = platform.args().iter().any(|arg| arg == "--smoke");
        let compact = smoke && crate::has("--compact");
        let fullscreen = platform.args().iter().any(|arg| arg == "--fullscreen");
        let window = platform.create_window(&WindowDesc {
            title: "LAST SERVICE  ·  終電".into(),
            size: Size {
                width: if compact { 640 } else { 1280 },
                height: if compact { 360 } else { 720 },
            },
            resizable: true,
            fullscreen,
        })?;
        let instance = GpuInstance::new(&Default::default())?;
        let mut surface = new_surface(&window, &instance)?;
        let gpu = GpuContext::new(
            &instance,
            &GpuContextDesc {
                hold_errors: smoke,
                ..Default::default()
            },
            Some(&surface),
        )?;
        crate::report_adapter(&gpu);
        let size = window.pixel_size();
        surface.configure(&gpu, size.width, size.height, PresentPolicy::Fifo)?;
        let session = Session::new(&gpu, surface.format().expect("configured surface"));
        platform.set_frame_cap(NonZeroU32::new(TICK_HZ));
        Ok(Self {
            session,
            surface,
            gpu,
            window,
            clock: RealClock::new(),
            steps: FixedStepDriver::default(),
            poses: Default::default(),
            input: Input::default(),
            captured: false,
            minimized: false,
            smoke,
            controls: smoke && crate::has("--controls"),
            tested_movement: [false; 3],
            tested_view: [false; 2],
            horde_check: smoke && crate::has("--horde"),
            frames: 0,
        })
    }

    fn capture(&mut self, enabled: bool) {
        if self.captured != enabled {
            self.window.set_relative_mouse(enabled);
            self.captured = enabled;
            self.input.dx = 0.;
            self.input.dy = 0.;
        }
    }

    fn restore_surface(&mut self) -> Result<(), AppInitError> {
        let mut surface = new_surface(&self.window, self.gpu.instance())?;
        let size = self.window.pixel_size();
        surface.configure(&self.gpu, size.width, size.height, PresentPolicy::Fifo)?;
        if surface.format() != self.surface.format() {
            return Err(AppInitError::msg("window changed GPU format"));
        }
        self.surface = surface;
        Ok(())
    }
}

impl App for Host {
    const METADATA: AppMetadata = AppMetadata {
        name: "Last Service",
        organization: "Sapphire",
        identifier: "dev.sapphire.lastservice",
        version: env!("CARGO_PKG_VERSION"),
    };

    fn init(platform: &mut Platform) -> Result<Self, AppInitError> {
        Self::open(platform).inspect_err(|err| report!("Failed to open Last Service: {err}"))
    }

    fn event(&mut self, _: &mut Platform, event: &Event) -> AppControl {
        match event {
            Event::Quit { .. } => return AppControl::Exit,
            Event::Window { event, .. } => match *event {
                WindowEvent::CloseRequested => return AppControl::Exit,
                WindowEvent::PixelSizeChanged { width, height } => {
                    self.surface.resize(width, height)
                }
                WindowEvent::FocusLost | WindowEvent::Minimized => {
                    self.minimized |= *event == WindowEvent::Minimized;
                    self.capture(false);
                    self.input.finish_tick();
                    self.input.held.clear();
                    self.input.focus_lost = true;
                }
                WindowEvent::Restored => {
                    self.minimized = false;
                    let size = self.window.pixel_size();
                    self.surface.resize(size.width, size.height);
                }
                _ => {}
            },
            // Keep pointer movement and key presses from the desktop out of
            // the scripted sequence. Window and quit events still work.
            _ if self.controls => {}
            Event::Key(key) if !key.repeat => {
                self.input.button(Button::Key(key.scancode), key.down);
            }
            Event::MouseButton(button) => {
                if !self.captured {
                    self.input.pointer(button.x, button.y, self.window.size());
                }
                self.input.button(Button::Mouse(button.button), button.down);
            }
            Event::MouseMotion(motion) => {
                if !self.captured {
                    self.input.pointer(motion.x, motion.y, self.window.size());
                }
                self.input.dx += motion.dx;
                self.input.dy += motion.dy;
            }
            _ => {}
        }
        AppControl::Continue
    }

    fn iterate(&mut self, platform: &mut Platform) -> AppControl {
        let delta = self.clock.update();
        // Scripted inputs must exercise the same ticks on hardware and on
        // slow software adapters. A skipped presentation consumes no input.
        let steps = self.steps.advance(if self.controls {
            if u64::from(self.session.frame) == self.frames {
                Duration::from_secs_f64(1. / f64::from(TICK_HZ))
            } else {
                Duration::ZERO
            }
        } else {
            delta
        });
        for tick_index in 0..steps.count {
            if self.controls {
                // Exercise the real key and mouse binding path on an unattended build.
                let step = self.session.frame;
                let tick = |key| Button::Key(key);
                // Seed 727. First person starts to the left of the former shoulder
                // sightline. Aim across to the lead infected and down for runners.
                self.input.button(
                    Button::Mouse(MouseButton::Right),
                    !self.horde_check && (25..=29).contains(&step),
                );
                if step == 28 && !self.horde_check {
                    let id = self.session.game.map.id as usize;
                    if self.session.game.first_person {
                        (self.input.dx, self.input.dy) = OPENING_AIM[id];
                    } else if matches!(id, 1 | 5) {
                        self.input.dy = 14.;
                    }
                }
                let edge = match step {
                    5 | 11 | 16 | 97 => Some(tick(Scancode::RETURN)), // Open guide, back, start and resume
                    2..=4 => Some(tick(Scancode::DOWN)),
                    13 | 14 if self.horde_check => Some(tick(Scancode::DOWN)),
                    24 if !self.horde_check => Some(tick(Scancode::SPACE)),
                    29 => Some(Button::Mouse(MouseButton::Left)),
                    36 => Some(tick(Scancode(Scancode::A.0 + 16))),
                    38 | 81 => Some(tick(Scancode(Scancode::A.0 + 2))), // Change view and switch back.
                    60 if self.horde_check => Some(tick(Scancode::X)),
                    6 | 8 => Some(tick(Scancode::RIGHT)),
                    70 => Some(tick(Scancode::SPACE)),
                    77 => Some(tick(Scancode::LEFT_SHIFT)),
                    83 => Some(tick(Scancode::ESCAPE)),
                    86 | 92 => Some(tick(Scancode(Scancode::A.0 + 2))), // Open and close signal log
                    _ => None,
                };
                if let Some(edge) = edge {
                    self.input.button(edge, true);
                    self.input.button(edge, false);
                }
                self.input
                    .button(tick(Scancode(Scancode::A.0 + 22)), (40..80).contains(&step));
                self.input
                    .button(tick(Scancode::TAB), (48..55).contains(&step));
                self.input.focus_lost = false;
            }
            if tick_index + 1 == steps.count {
                self.poses.remember(
                    (self.session.mode == crate::Mode::Play).then_some(&self.session.game),
                );
            }
            let before_view = self.session.game.first_person;
            self.session.tick(&self.input);
            if self.controls {
                self.tested_movement[0] |= self.session.game.pos.y > 1.0;
                self.tested_movement[1] |= self.session.game.dash > 0.;
                self.tested_movement[2] |= self.session.show_map;
                if self.session.mode == crate::Mode::Play && self.input.pressed("C") {
                    let changed = before_view != self.session.game.first_person;
                    if self.session.frame == 39 {
                        self.tested_view[0] = changed;
                    } else if self.session.frame == 82 {
                        self.tested_view[1] = changed;
                    }
                }
            }
            self.input.finish_tick();
            if self.session.quit() {
                return AppControl::Exit;
            }
        }
        // FIFO follows the display during play. Keep the 60 Hz cap in menus
        // and in the scripted 120-frame desktop test.
        let cap = if self.session.mode == crate::Mode::Play && !self.smoke {
            None
        } else {
            NonZeroU32::new(TICK_HZ)
        };
        if platform.frame_cap() != cap {
            platform.set_frame_cap(cap);
        }
        self.capture(
            !self.smoke
                && !self.minimized
                && self.window.has_keyboard_focus()
                && !self.input.focus_lost
                && self.session.capture_mouse(),
        );

        if self.smoke && self.clock.elapsed() > Duration::from_secs(300) {
            report!("Smoke test timed out after {} frames", self.frames);
            return AppControl::Fail;
        }
        if self.minimized {
            return AppControl::Continue;
        }
        let skip = match self.surface.acquire() {
            SurfaceAcquire::Frame(frame) => {
                let (width, height) = frame.size();
                self.poses
                    .present(&mut self.session, steps.alpha, |session, offset| {
                        session.render_at(&self.gpu, frame.view(), width, height, offset)
                    });
                frame.present();
                self.frames += 1;
                if let Some(error) = self.gpu.first_error() {
                    report!("GPU failure: {error}");
                    return AppControl::Fail;
                }
                if self.smoke && self.frames == 120 {
                    if self.controls {
                        let g = &self.session.game;
                        report!(
                            "District {} / jump, dash, map {:?}",
                            g.map.id,
                            self.tested_movement
                        );
                        report!("Camera toggle and return {:?}", self.tested_view);
                        report!(
                            "Control check: {:?}, {} kills, pistol {}, z={}",
                            self.session.mode,
                            g.kills,
                            g.pistol,
                            g.pos.z
                        );
                        if self.session.mode != crate::Mode::Play
                            || g.horde != self.horde_check
                            || g.kills < if self.horde_check { 5 } else { 1 }
                            || self.session.log_open
                            || !g.pistol
                            || g.pos.z > 6.
                            || !self.tested_movement.iter().all(|x| *x)
                            || !self.tested_view.iter().all(|x| *x)
                        {
                            return AppControl::Fail;
                        }
                    }
                    report!(
                        "Presented 120 frames at {width}×{height} in {:.2}s",
                        self.clock.elapsed().as_secs_f32()
                    );
                    return AppControl::Exit;
                }
                return AppControl::Continue;
            }
            SurfaceAcquire::Skip(reason) => reason,
        };
        match skip {
            SkipReason::Occluded => {
                if !self.smoke && self.session.mode == crate::Mode::Play {
                    self.input.focus_lost = true;
                }
                std::thread::sleep(Duration::from_millis(30));
            }
            SkipReason::Lost => {
                if let Err(err) = self.restore_surface() {
                    report!("Failed to recover window surface: {err}");
                    return AppControl::Fail;
                }
            }
            SkipReason::DeviceLost | SkipReason::Validation | SkipReason::Unconfigured => {
                report!("Cannot present the game: {skip:?}");
                return AppControl::Fail;
            }
            _ => {}
        }
        AppControl::Continue
    }

    fn quit(&mut self, _: &mut Platform) {
        self.capture(false);
    }
}

pub fn run() {
    let options = RunOptions {
        background: std::env::args_os().any(|arg| arg == "--background"),
        ..Default::default()
    };
    if sapphire_platform::run_with::<Host>(options) != std::process::ExitCode::SUCCESS {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_replay_aims_at_six_different_first_person_targets() {
        use crate::game::{Game, Input};
        for (id, (dx, dy)) in OPENING_AIM.into_iter().enumerate() {
            let mut g = Game::at(727, id as u8, false);
            g.first_person = true;
            for t in 25..=29 {
                let look = if t == 28 {
                    Vec2::new(dx, -dy) * 0.00265 * (1. - 0.42 * g.aim)
                } else {
                    Vec2::ZERO
                };
                g.tick(Input {
                    look,
                    aim: true,
                    fire: t == 29,
                    ..Input::default()
                });
            }
            assert_eq!(
                g.kills,
                1,
                "district {id}, target {:?}, aim {:?}",
                g.enemies[0].head_center(),
                g.forward()
            );
        }
    }

    #[test]
    fn taps_and_motion_are_consumed_on_the_first_tick_only() {
        let mut input = Input::default();
        let fire = Button::Mouse(MouseButton::Left);
        let forward = Button::Key(Scancode::W);
        input.button(fire, true);
        input.button(fire, false);
        input.button(forward, true);
        input.dx = 8.;
        input.dy = -4.;
        assert!(input.pressed("LMB") && !input.down("LMB"));
        assert!(input.pressed("W") && input.down("W"));

        input.finish_tick();
        input.button(forward, true);
        assert!(!input.pressed("LMB") && !input.pressed("W"));
        assert!(input.down("W"));
        assert_eq!((input.dx, input.dy), (0., 0.));
    }

    #[test]
    fn releasing_one_shift_key_does_not_cancel_the_other() {
        let mut input = Input::default();
        input.button(Button::Key(Scancode::LEFT_SHIFT), true);
        input.button(Button::Key(Scancode::RIGHT_SHIFT), true);
        input.button(Button::Key(Scancode::LEFT_SHIFT), false);
        assert!(input.down("SHIFT"));
        input.button(Button::Key(Scancode::RIGHT_SHIFT), false);
        assert!(!input.down("SHIFT"));
    }

    #[test]
    fn pointer_uses_window_coordinates_and_clamps_outside_drags() {
        let mut input = Input::default();
        let size = Size {
            width: 1280,
            height: 720,
        };
        input.pointer(320., 540., size);
        assert_eq!(input.mouse, Vec2::new(0.25, 0.75));
        input.pointer(-8., 800., size);
        assert_eq!(input.mouse, Vec2::new(0., 1.));
    }
}
