//! Generator for `examples/walker_showcase.film.jsonc`: a vertical short (`--secs`, 39.69 for the long cut), the 3D walker turning in the
//! middle over a wall of many small drifting footage panels (`Layer::wall`), a neon hue over everything and a
//! gentle grade, the track under it. The film names its files relative to the asset root (`-A`):
//!
//!   wall-*.mp4    the small clips (any number; this lists them from --wall)
//!   device.mov    the walker turn with alpha (ProRes 4444), the screen footage already on its glass
//!   gym-*.mp4     with --swap SECS: the clip set the wall changes to on that beat (a cascade)
//!   end.mp4       with --cut SECS: the real clip (his hand taking the walker) that fades in at that time
//!   track.wav     the soundtrack (track.mp3 or any audio file; `--track NAME`)
//!
//!   cargo run --release --example walker_showcase -- --secs 40.81 --swap 12.361 --cut 33.908 --track track.wav --wall ASSET_DIR -o examples/walker_showcase.film.jsonc
//!   showreel render examples/walker_showcase.film.jsonc -A ASSET_DIR -o out.mp4
//!
//! The pokewalker repo's `software/pw-shorts/tools/showcase/` makes the assets (README there).
use showreel::color::Color;
use showreel::grade::Grade;
use showreel::layer::{Layer, WallSpec};
use showreel::audio::Audio;
use showreel::ease::Easing;
use showreel::motion::{Motion, MotionKind};
use showreel::time::Time;
use showreel::timeline::{Film, Scene};

const DEFAULT_SECS: f64 = 15.6;

fn main() -> anyhow::Result<()> {
    let mut out = std::path::PathBuf::from("walker_showcase.film.jsonc");
    let mut wall_dir = std::path::PathBuf::from(".");
    let mut secs = DEFAULT_SECS;
    let mut track = String::from("track.mp3");
    let mut swap: Option<f64> = None;
    let mut cut: Option<f64> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" | "-o" => out = args.next().unwrap_or_default().into(),
            "--wall" => wall_dir = args.next().unwrap_or_default().into(),
            "--secs" => secs = args.next().unwrap_or_default().parse()?,
            "--track" => track = args.next().unwrap_or_default(),
            "--swap" => swap = Some(args.next().unwrap_or_default().parse()?),
            "--cut" => cut = Some(args.next().unwrap_or_default().parse()?),
            other => eprintln!("ignoring unknown argument {other:?}"),
        }
    }
    let names = |prefix: &str| -> anyhow::Result<Vec<String>> {
        let mut v: Vec<String> = std::fs::read_dir(&wall_dir)?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| n.starts_with(prefix) && n.ends_with(".mp4"))
            .collect();
        v.sort();
        Ok(v)
    };
    let clips = names("wall-")?;
    anyhow::ensure!(!clips.is_empty(), "no wall-*.mp4 in {}", wall_dir.display());

    // The wall runs to `cut` (where the film match-cuts into the real clip) when there is one.
    let wall_end = cut.map(|c| c + 0.2).unwrap_or(secs);
    let base = WallSpec {
        frame: (1080.0, 1920.0),
        cols: 4,
        speed: 55.0,
        gap: 0.012,
        opacity: 0.62,
        max_width: 320,
        seed: 5,
        ..Default::default()
    };
    let mut scene = Scene::new(secs)
        .named("showcase")
        .background(Color::rgb(6, 6, 14))
        .grade(Grade::default().contrast(0.14).saturation(0.22).vignette(0.3));
    match swap {
        None => {
            scene = scene.layers(Layer::wall(&clips, &WallSpec { over: Time::secs(wall_end), ..base }));
        }
        Some(at) => {
            let gym = names("gym-")?;
            anyhow::ensure!(!gym.is_empty(), "no gym-*.mp4 in {}", wall_dir.display());
            scene = scene.layers(Layer::wall(
                &clips,
                &WallSpec { over: Time::secs(at), exit: Some(Motion::fade(0.12)), ..base.clone() },
            ));
            scene = scene.layers(Layer::wall(
                &gym,
                &WallSpec {
                    from: Time::secs(at),
                    over: Time::secs(wall_end - at),
                    stagger: Time::secs(0.1),
                    enter: Some(Motion::new(MotionKind::Scale { from: 0.3 }, 0.18).eased(Easing::OutBack)),
                    exit: cut.map(|_| Motion::new(MotionKind::Scale { from: 1.8 }, 0.9).eased(Easing::InCubic)),
                    opacity: 0.85,
                    seed: 11,
                    ..base
                },
            ));
        }
    }
    // The 3D walker is already where the real one will be; with `cut` the real clip fades in under it (the empty
    // wall, then his hand coming in from the left), his hand closes on it 1.0 s later, and the virtual walker
    // cross-fades into the real one a few frames later.
    let device_end = cut.map(|c| c + 1.16).unwrap_or(secs);
    let mut device = Layer::clip("device.mov").lasting(Time::secs(device_end)).mute().z(500);
    if cut.is_some() {
        device = device.exiting(Motion::fade(0.14));
    }
    scene = scene.layer(device);
    if let Some(c) = cut {
        scene = scene.layer(
            Layer::clip("end.mp4").from(Time::secs(c)).lasting(Time::secs(secs - c)).entering(Motion::fade(0.3)).mute().z(400),
        );
    }
    scene = scene.layer(
        Layer::gradient(vec![(0.0, Color::rgba(255, 40, 190, 70)), (1.0, Color::rgba(40, 190, 255, 70))], 62.0).z(900),
    );
    let film = Film::new(1080, 1920, 30.0)
        .title("Pokewalker showcase")
        .background(Color::rgb(6, 6, 14))
        .open(scene)
        .sound(Audio::track(track));
    let errs = film.validate();
    if !errs.is_empty() {
        for e in &errs {
            eprintln!("error: {e}");
        }
        anyhow::bail!("the film does not validate");
    }
    std::fs::write(&out, film.to_json()?)?;
    println!("{} written", out.display());
    Ok(())
}
