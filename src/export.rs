//! Windowless capture. Sample the fixed-step session at absolute times so a
//! proof, an individual still and a movie agree even at non-divisor frame rates.
use std::{
    collections::VecDeque,
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
    sync::mpsc,
};

use anyhow::{Context, Result, bail, ensure};
use sapphire_rhi::{GpuContext, GpuContextDesc, GpuInstance, wgpu};
use sapphire_time::TICK_HZ;

use crate::{Session, host::Input};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

#[derive(Clone, Copy)]
enum Mode {
    Movie(u32),
    Still(f64),
    Proof(f64),
}

impl Mode {
    fn frames(self, seconds: f64) -> u64 {
        match self {
            Self::Movie(fps) => (seconds * f64::from(fps)).round().max(1.) as u64,
            Self::Still(_) => 1,
            Self::Proof(interval) => {
                // Exclude the end point even when e.g. 2.1 / 0.7 rounds up by one ULP.
                (seconds / interval).next_down().ceil().max(1.) as u64
            }
        }
    }

    fn tick(self, frame: u64) -> u64 {
        let hz = f64::from(TICK_HZ);
        match self {
            Self::Movie(fps) => (frame as f64 * hz / f64::from(fps)).round() as u64,
            Self::Still(time) => (time * hz).round() as u64,
            Self::Proof(interval) => (frame as f64 * interval * hz).round() as u64,
        }
    }
}

struct Capture {
    width: u32,
    height: u32,
    seconds: f64,
    mode: Mode,
    out: PathBuf,
}

impl Capture {
    fn parse() -> Result<Self> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let value = |key: &str| -> Result<Option<&str>> {
            let Some(index) = args.iter().position(|arg| arg == key) else {
                return Ok(None);
            };
            let arg = args.get(index + 1).filter(|v| !v.starts_with("--"));
            Ok(Some(
                arg.with_context(|| format!("Missing value for {key}"))?,
            ))
        };
        let width: u32 = value("--width")?
            .unwrap_or("1920")
            .parse()
            .context("--width")?;
        let height: u32 = value("--height")?
            .unwrap_or("1080")
            .parse()
            .context("--height")?;
        let seconds: f64 = value("--seconds")?
            .unwrap_or("60")
            .parse()
            .context("--seconds")?;
        ensure!(width > 0 && height > 0, "Dimensions must be positive");
        ensure!(seconds.is_finite() && seconds > 0., "Invalid duration");
        let (mode, default_path) = match (value("--still")?, value("--proof")?) {
            (Some(_), Some(_)) => bail!("Choose either --proof or --still"),
            (Some(time), None) => {
                let time: f64 = time.parse().context("--still")?;
                ensure!(time.is_finite() && time >= 0., "Invalid still time");
                (Mode::Still(time), "captures/example.png")
            }
            (None, Some(interval)) => {
                let interval: f64 = interval.parse().context("--proof")?;
                ensure!(
                    interval.is_finite() && interval > 0.,
                    "Invalid proof interval"
                );
                (Mode::Proof(interval), "captures/proof")
            }
            (None, None) => {
                ensure!(
                    width.is_multiple_of(2) && height.is_multiple_of(2),
                    "H.264 requires even dimensions"
                );
                let fps = value("--fps")?.unwrap_or("60").parse().context("--fps")?;
                ensure!(fps > 0, "--fps must be positive");
                (Mode::Movie(fps), "captures/raw.mp4")
            }
        };
        let out = value("--out")?.unwrap_or(default_path).into();
        Ok(Self {
            width,
            height,
            seconds,
            mode,
            out,
        })
    }

    fn encode(&self, gpu: &GpuContext, session: &mut Session) -> Result<()> {
        let Self {
            width,
            height,
            mode,
            ref out,
            ..
        } = *self;
        if matches!(mode, Mode::Proof(_)) {
            fs::create_dir_all(out)?;
        } else if let Some(dir) = out.parent() {
            fs::create_dir_all(dir)?;
        }
        if let Mode::Movie(fps) = mode {
            let mut ffmpeg = Command::new("ffmpeg")
                .args(["-hide_banner", "-loglevel", "error", "-y"])
                .args(["-f", "rawvideo", "-pixel_format", "rgba"])
                .args(["-video_size", &format!("{width}x{height}")])
                .args(["-framerate", &fps.to_string(), "-i", "pipe:0", "-an"])
                .args(["-vf", "scale=out_color_matrix=bt709:out_range=tv"])
                .args([
                    "-colorspace",
                    "bt709",
                    "-color_primaries",
                    "bt709",
                    "-color_trc",
                    "bt709",
                ])
                .args(["-c:v", "libx264", "-preset", "fast", "-crf", "15"])
                .args(["-pix_fmt", "yuv420p", "-movflags", "+faststart"])
                .arg(out)
                .stdin(Stdio::piped())
                .spawn()
                .context("Starting FFmpeg for movie capture")?;
            let pipe = ffmpeg.stdin.as_mut().context("Missing FFmpeg input")?;
            let result = self.render(gpu, session, |_, rgba| {
                pipe.write_all(rgba)
                    .context("Streaming RGBA frames to FFmpeg")
            });
            // wait closes stdin, allowing the encoder to flush its final frames.
            let status = ffmpeg.wait()?;
            result?;
            ensure!(status.success(), "FFmpeg exited with {status}");
            Ok(())
        } else {
            self.render(gpu, session, |index, rgba| {
                let path = match mode {
                    Mode::Proof(_) => out.join(format!("{index:04}.png")),
                    _ => out.clone(),
                };
                image::save_buffer_with_format(
                    &path,
                    rgba,
                    width,
                    height,
                    image::ExtendedColorType::Rgba8,
                    image::ImageFormat::Png,
                )
                .with_context(|| format!("Writing {}", path.display()))
            })
        }
    }

    fn render(
        &self,
        gpu: &GpuContext,
        session: &mut Session,
        mut write: impl FnMut(u64, &[u8]) -> Result<()>,
    ) -> Result<()> {
        let Self {
            width,
            height,
            mode,
            seconds,
            ..
        } = *self;
        let device = gpu.device();
        let limits = device.limits();
        ensure!(
            width.max(height) <= limits.max_texture_dimension_2d,
            "Capture exceeds GPU texture limit"
        );
        let row = width * 4;
        let pitch = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let size = u64::from(pitch) * u64::from(height);
        ensure!(
            size <= limits.max_buffer_size,
            "Capture exceeds GPU readback limit"
        );
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Capture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&Default::default());
        let count = mode.frames(seconds);
        let input = Input::default();
        let replay = std::env::args()
            .skip_while(|s| s != "--inputs")
            .nth(1)
            .map(|s| Input::replay(&s))
            .unwrap_or_default();
        let mut tick = 0;
        let mut packed = Vec::new();
        let mut reusable = None;
        let mut pending = VecDeque::new();
        let mut next = 0;
        // Queue up to three copies. Only wait for the oldest submission while
        // the GPU continues working on later frames during PNG or pipe writes.
        for index in 0..count {
            while next < count && pending.len() < 3 {
                let until = mode.tick(next);
                for k in tick..until {
                    session.tick(replay.get(k as usize).unwrap_or(&input));
                }
                if !replay.is_empty() {
                    let g = &session.game;
                    report!(
                        "t={:.2} pos {:.2?}, yaw {:.3}, pitch {:.3}, health {:.0}, {} kills, {} {}, {:?}, threat {:.2}, air {:.2}m",
                        g.time,
                        g.pos,
                        g.yaw,
                        g.pitch,
                        g.hp,
                        g.kills,
                        g.weapon_name(),
                        if g.pistol {
                            "unlimited".to_owned()
                        } else {
                            format!("{}+{}", g.magazine(), g.stock())
                        },
                        g.phase,
                        g.threat,
                        g.pos.y
                    );
                }
                tick = until;
                session.render(gpu, &view, width, height);
                if let Some(error) = gpu.first_error() {
                    bail!("GPU failure on frame {next}: {error}");
                }
                let buffer = reusable.take().unwrap_or_else(|| {
                    device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("Capture readback"),
                        size,
                        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                        mapped_at_creation: false,
                    })
                });
                let mut encoder = device.create_command_encoder(&Default::default());
                encoder.copy_texture_to_buffer(
                    target.as_image_copy(),
                    wgpu::TexelCopyBufferInfo {
                        buffer: &buffer,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(pitch),
                            rows_per_image: Some(height),
                        },
                    },
                    target.size(),
                );
                let (tx, rx) = mpsc::channel();
                encoder.map_buffer_on_submit(&buffer, wgpu::MapMode::Read, .., move |result| {
                    let _ = tx.send(result);
                });
                let submission = gpu.queue().submit([encoder.finish()]);
                pending.push_back((buffer, submission, rx));
                next += 1;
            }
            let (buffer, submission, rx) = pending.pop_front().context("Missing capture frame")?;
            device.poll(wgpu::PollType::Wait {
                submission_index: Some(submission),
                timeout: None,
            })?;
            rx.recv()??;
            let bytes = buffer.get_mapped_range(..)?;
            if row == pitch {
                write(index, &bytes)?;
            } else {
                packed.clear();
                for line in bytes.chunks_exact(pitch as usize) {
                    packed.extend_from_slice(&line[..row as usize]);
                }
                write(index, &packed)?;
            }
            drop(bytes);
            buffer.unmap();
            reusable = Some(buffer);
            if (index + 1) % 60 == 0 {
                report!("Captured {} / {count} frames", index + 1);
            }
        }
        // The final frame starts before the end of the movie. Record any cues
        // during its remaining ticks, including the tail of a sparse proof.
        let end = match mode {
            Mode::Movie(_) => mode.tick(count),
            Mode::Proof(_) => Mode::Still(seconds).tick(0),
            Mode::Still(_) => tick,
        };
        for _ in tick..end {
            session.tick(&input);
        }
        Ok(())
    }
}

fn capture() -> Result<()> {
    let options = Capture::parse()?;
    if matches!(options.mode, Mode::Movie(_)) {
        fs::create_dir_all("captures")?;
    }
    let instance = GpuInstance::new(&Default::default())?;
    let gpu = GpuContext::new(
        &instance,
        &GpuContextDesc {
            hold_errors: true,
            ..Default::default()
        },
        None,
    )?;
    crate::report_adapter(&gpu);
    let mut session = Session::new(&gpu, FORMAT);
    options.encode(&gpu, &mut session)?;
    if matches!(options.mode, Mode::Movie(_)) {
        session.audio.export("captures/events.tsv");
    }
    report!("Wrote {}", options.out.display());
    Ok(())
}

pub fn run() {
    if let Err(error) = capture() {
        report!("Capture failed: {error:#}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::Mode;

    #[test]
    fn sampling_matches_across_modes() {
        assert_eq!(Mode::Movie(30).frames(48.), 1440);
        assert_eq!(Mode::Movie(24).tick(1152), 2880);
        assert_eq!(Mode::Movie(24).tick(84), Mode::Still(3.5).tick(0));
        assert_eq!(Mode::Proof(0.25).tick(14), Mode::Movie(30).tick(105));
        assert_eq!(Mode::Proof(0.75).frames(4.), 6);
        assert_eq!(Mode::Proof(0.7).frames(2.1), 3);
    }
}
