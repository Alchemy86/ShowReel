//! Generator for `examples/walker_showcase.film.jsonc`: a 15.6 s vertical short, the 3D walker turning in the
//! middle over a wall of many small drifting footage panels (`Layer::wall`), a neon hue over everything and a
//! gentle grade, the track under it. The film names its files relative to the asset root (`-A`):
//!
//!   wall-*.mp4    the small clips (any number; this lists them from --wall)
//!   device.mov    the walker turn with alpha (ProRes 4444), the screen footage already on its glass
//!   track.mp3     the soundtrack
//!
//!   cargo run --release --example walker_showcase -- --wall ASSET_DIR -o examples/walker_showcase.film.jsonc
//!   showreel render examples/walker_showcase.film.jsonc -A ASSET_DIR -o out.mp4
//!
//! The pokewalker repo's `software/pw-shorts/tools/showcase/` makes the assets (README there).
use showreel::color::Color;
use showreel::grade::Grade;
use showreel::layer::{Layer, WallSpec};
use showreel::audio::Audio;
use showreel::time::Time;
use showreel::timeline::{Film, Scene};

const SECS: f64 = 15.6;

fn main() -> anyhow::Result<()> {
    let mut out = std::path::PathBuf::from("walker_showcase.film.jsonc");
    let mut wall_dir = std::path::PathBuf::from(".");
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" | "-o" => out = args.next().unwrap_or_default().into(),
            "--wall" => wall_dir = args.next().unwrap_or_default().into(),
            other => eprintln!("ignoring unknown argument {other:?}"),
        }
    }
    let mut clips: Vec<String> = std::fs::read_dir(&wall_dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with("wall-") && n.ends_with(".mp4"))
        .collect();
    clips.sort();
    anyhow::ensure!(!clips.is_empty(), "no wall-*.mp4 in {}", wall_dir.display());

    let spec = WallSpec {
        frame: (1080.0, 1920.0),
        cols: 4,
        over: Time::secs(SECS),
        speed: 55.0,
        gap: 0.012,
        opacity: 0.62,
        seed: 5,
        ..Default::default()
    };
    let mut scene = Scene::new(SECS)
        .named("showcase")
        .background(Color::rgb(6, 6, 14))
        .grade(Grade::default().contrast(0.14).saturation(0.22).vignette(0.3))
        .layers(Layer::wall(&clips, &spec));
    scene = scene
        .layer(Layer::clip("device.mov").lasting(Time::secs(SECS)).mute().z(500))
        .layer(
            Layer::gradient(vec![(0.0, Color::rgba(255, 40, 190, 70)), (1.0, Color::rgba(40, 190, 255, 70))], 62.0).z(900),
        );
    let film = Film::new(1080, 1920, 30.0)
        .title("Pokewalker showcase")
        .background(Color::rgb(6, 6, 14))
        .open(scene)
        .sound(Audio::track("track.mp3"));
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
