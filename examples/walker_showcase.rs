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
    let mut swap2: Option<f64> = None;
    let mut cut: Option<f64> = None;
    let mut handover = 0.44;
    let mut bands = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" | "-o" => out = args.next().unwrap_or_default().into(),
            "--wall" => wall_dir = args.next().unwrap_or_default().into(),
            "--secs" => secs = args.next().unwrap_or_default().parse()?,
            "--track" => track = args.next().unwrap_or_default(),
            "--swap" => swap = Some(args.next().unwrap_or_default().parse()?),
            "--swap2" => swap2 = Some(args.next().unwrap_or_default().parse()?),
            "--handover" => handover = args.next().unwrap_or_default().parse()?,
            "--bands" => bands = true,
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
        max_width: 256,
        seed: 5,
        ..Default::default()
    };
    let mut scene = Scene::new(secs)
        .named("showcase")
        .background(Color::rgb(6, 6, 14))
        .grade(Grade::default().contrast(0.14).saturation(0.22).vignette(0.3));
    let cascade = |from: f64, over: f64, seed: u64, opacity: f64, leaving: bool| WallSpec {
        from: Time::secs(from),
        over: Time::secs(over),
        stagger: Time::secs(0.1),
        enter: Some(Motion::new(MotionKind::Scale { from: 0.3 }, 0.18).eased(Easing::OutBack)),
        exit: if leaving { Some(Motion::new(MotionKind::Scale { from: 1.8 }, 0.35).eased(Easing::InCubic)) } else { Some(Motion::fade(0.12)) },
        opacity,
        seed,
        ..base.clone()
    };
    // Up to three clip sets, each a wall of its own cascading in on a beat: the opening set (`wall-*`), the gym set
    // (`gym-*`) from `swap`, the portal set (`portal-*`) from `swap2`; the last one drops away with the cut.
    let sets: Vec<(&str, Option<f64>)> = vec![("wall-", None), ("gym-", swap), ("portal-", swap2)];
    let active: Vec<&(&str, Option<f64>)> = sets.iter().filter(|(p, s)| *p == "wall-" || s.is_some()).collect();
    for (k, (prefix, start)) in active.iter().enumerate() {
        let names = names(prefix)?;
        anyhow::ensure!(!names.is_empty(), "no {prefix}*.mp4 in {}", wall_dir.display());
        let end = if k + 1 < active.len() { active[k + 1].1.unwrap_or(wall_end) } else { wall_end };
        let begin = start.unwrap_or(0.0);
        let last = k + 1 == active.len();
        let mut spec = cascade(begin, end - begin, 5 + 6 * k as u64, if k == 0 { 0.62 } else { 0.85 }, last && cut.is_some());
        if k == 0 {
            spec.stagger = Time::ZERO;
            spec.enter = None;
        }
        scene = scene.layers(Layer::wall(&names, &spec));
    }
    // The 3D walker is already where the real one will be; with `cut` the real clip fades in under it (the empty
    // wall, then his hand coming in from the left), his hand closes on it 1.0 s later, and the virtual walker
    // cross-fades into the real one a few frames later.
    let device_end = cut.map(|c| c + handover).unwrap_or(secs);
    let mut device = Layer::clip("device.mov").lasting(Time::secs(device_end)).mute().z(500);
    if cut.is_some() {
        device = device.exiting(Motion::fade(0.1));
    }
    scene = scene.layer(device);
    if let Some(c) = cut {
        scene = scene.layer(
            Layer::clip("end.mp4").from(Time::secs(c)).lasting(Time::secs(secs - c)).entering(Motion::fade(0.1)).mute().z(400),
        );
    }
    if bands {
        let top = Time::secs(wall_end);
        // top: the tester marquee (128 px); bottom: the feature ticker (84 px) over the live stream's parade (128 px)
        let bottom = 1.0 - 0.012 - 128.0 / 1920.0;
        for (asset, fy, fh) in [
            ("marquee.mov", 0.012, 128.0 / 1920.0),
            ("ticker.mov", bottom - 84.0 / 1920.0, 84.0 / 1920.0),
            ("parade.mov", bottom, 128.0 / 1920.0),
        ] {
            scene = scene.layer(
                Layer::clip(asset).frac(0.0, fy, 1.0, fh).lasting(top).exiting(Motion::fade(0.2)).mute().z(450),
            );
        }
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
