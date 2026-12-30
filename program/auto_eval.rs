//! Throwaway: what `lumetri.autoBasic` does to real footage. Not part of the pull request.
//!
//! `auto_eval <out dir> <label> <name>=<file>@<seconds>...`: opens each file with FilmCraft's own
//! decoders, makes a sequence from it, runs Auto at that time and writes the frame before and after
//! as PNG, and one JSON line per shot with the written values and measurements of both pictures.

use filmcraft_engine::Session;
use filmcraft_time::Tick;
use serde_json::{Value, json};

/// Mean and median luminance (linear, and as the 0..255 signal) and the share of clipped pixels.
fn measure(px: &[u8]) -> Value {
    let (mut lin, mut sig, mut low, mut high, mut neutral) = (Vec::new(), Vec::new(), 0usize, 0usize, 0usize);
    for p in px.chunks_exact(4) {
        let [r, g, b] = [p[0], p[1], p[2]].map(|v| filmcraft_color::srgb_to_linear(f32::from(v) / 255.0));
        let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        lin.push(y);
        // the near-neutral test of `auto_tone::solve`, which needs 10 % of the pixels for a white balance
        let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
        neutral += usize::from(mx > 1e-4 && (mx - mn) / mx < 0.25 && (0.02..=0.9).contains(&y) && mx < 0.95);
        sig.push(filmcraft_color::linear_to_srgb(y) * 255.0);
        low += usize::from(p[0].max(p[1]).max(p[2]) <= 2);
        high += usize::from(p[0].max(p[1]).max(p[2]) >= 253);
    }
    sig.sort_by(f32::total_cmp);
    let n = lin.len() as f32;
    let at = |q: f32| sig[((n - 1.0) * q) as usize];
    let log_mean = (lin.iter().map(|v| v.max(1e-4).ln()).sum::<f32>() / n).exp();
    json!({
        "meanLinear": lin.iter().sum::<f32>() / n, "logMeanLinear": log_mean,
        "meanSignal": sig.iter().sum::<f32>() / n, "medianSignal": at(0.5), "p1": at(0.01), "p99": at(0.99),
        "shadowsClipped": low as f32 / n * 100.0, "highlightsClipped": high as f32 / n * 100.0, "nearNeutral": neutral as f32 / n * 100.0,
    })
}

fn frame(s: &Session, t: Tick, path: &str) -> Value {
    let img = s.try_render_program_at(0.5, t).expect("the frame renders");
    let (w, h, px) = (img.w as u32, img.h as u32, img.over_black_rgba8());
    let out = measure(&px);
    std::fs::write(path, filmcraft_export::encode_png(px, w, h).expect("png")).expect("written");
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, label, shots @ ..] = &args[..] else { panic!("auto_eval <out dir> <label> <name>=<file>@<seconds>...") };
    for shot in shots {
        let (name, rest) = shot.split_once('=').expect("name=file@seconds");
        let (file, at) = rest.rsplit_once('@').expect("name=file@seconds");
        let mut s = Session::default();
        let r = s.execute("file.import", json!({"paths": [file]})).expect("import");
        let item = r["items"][0].as_u64().unwrap_or_else(|| panic!("{file}: {r}"));
        s.execute("file.newSequenceFromClip", json!({"items": [item]})).expect("sequence");
        let t = s.sequence_rate().snap(Tick::from_seconds_f64(at.parse().expect("seconds")));
        s.execute("playhead.set", json!({"time": t.0})).expect("playhead");
        let q = s.active_sequence().expect("sequence");
        let clip = q.video_tracks[0].item_at(t).expect("a clip at the time").id.0;
        let info = s.project.item(filmcraft_project::ItemId(item)).and_then(|i| i.as_media()).and_then(|m| m.info.video.clone()).expect("video");
        let before = frame(&s, t, &format!("{dir}/{name}-original.png"));
        let auto = s.execute("lumetri.autoBasic", json!({"clips": [clip]}));
        let (values, after) = match auto {
            Ok(v) => (v["clips"][0].clone(), frame(&s, t, &format!("{dir}/{name}-{label}.png"))),
            Err(e) => (json!({"error": e.to_string()}), Value::Null),
        };
        println!(
            "{}",
            json!({"shot": name, "label": label, "seconds": at, "codec": info.codec, "size": [info.width, info.height],
                   "strength": filmcraft_render::auto_tone::EXPOSURE_STRENGTH, "values": values, "before": before, "after": after})
        );
    }
}
