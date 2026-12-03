//! Compare the edited program with the decoded timecoded camera files and stereo recorder.

use super::{Driver, make_movie, session_empty};
use filmcraft_engine::Session;
use filmcraft_engine::project::ItemId;
use filmcraft_media::DemoScene;
use filmcraft_time::FrameRate;
use serde_json::json;

const FRAMES: usize = 12;
const SAMPLES: usize = FRAMES * 2000; // 48 kHz at 24 fps

fn program(session: &Session, frame: i64) -> Vec<u8> {
    session.render_program_at(1.0, FrameRate::FPS_24.tick_of(frame)).unwrap().over_black_rgba8()
}

fn check_picture(session: &Session, at: i64, item: ItemId, source_frame: i64) {
    let provider = session.media.provider(session.project.clone(), session.services.clone());
    let expected = filmcraft_render::render_item(&session.project, item, FrameRate::FPS_24.tick_of(source_frame), 1.0, &provider).unwrap().over_black_rgba8();
    let actual = program(session, at);
    assert_eq!(actual.len(), expected.len());
    assert!(expected.chunks_exact(4).any(|rgba| rgba[..3].iter().any(|c| *c > 64)), "the source picture is visible");
    let mean_error = actual.iter().zip(expected).map(|(a, b)| f64::from(a.abs_diff(b))).sum::<f64>() / actual.len() as f64;
    assert!(mean_error < 1.0, "program frame {at} vs source {item:?} frame {source_frame}: mean byte error {mean_error}");
}

fn check_recorder(session: &Session, recorder: ItemId) {
    let provider = session.media.provider(session.project.clone(), session.services.clone());
    let mix = filmcraft_render::audio::mix_sequence(&session.project, session.active_sequence().unwrap(), 0, SAMPLES, &provider);
    let raw = session.source(recorder).unwrap().audio(0, SAMPLES, 48_000).unwrap();
    assert_eq!(raw.channels.len(), 2);
    assert_eq!(mix.channels.len(), raw.channels.len());
    for (index, (channel, expected)) in mix.channels.iter().zip(raw.channels).enumerate() {
        assert_eq!(channel.len(), SAMPLES);
        assert_eq!(expected.len(), SAMPLES);
        assert!(expected.iter().all(|v| v.abs() > 0.04), "channel {index} must carry the recorder signal throughout the edit");
        assert!(channel.iter().all(|v| v.is_finite()), "non-finite sample on channel {index}");
        let max_error = channel.iter().zip(expected).map(|(a, b)| (a - b).abs()).fold(0.0f32, f32::max);
        assert!(max_error < 1e-4, "recorder channel {index} across the cuts: max error {max_error}");
    }
}

#[test]
fn camera_restarts_keep_their_gap_and_recorder_through_cuts_and_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let paths = ["A1.mxf", "A2.mxf", "B.mxf", "recorder.wav"].map(|name| dir.path().join(name));
    // 1001 seconds is an exact frame boundary at both 24 fps and the WAV display rate (24000/1001).
    let start = 24 * 1001;
    for (path, (scene, offset, frames)) in
        paths.iter().zip([(DemoScene::OceanSunset, 0, 4), (DemoScene::CityNight, 8, 4), (DemoScene::Forest, 0, FRAMES as i64)])
    {
        make_movie(path, scene, frames, Some(start + offset));
    }
    let stereo: Vec<f32> = (0..SAMPLES)
        .flat_map(|i| {
            let v = (i % 317) as f32 / 2048.0 + 0.11;
            [v, -v * 0.45]
        })
        .collect();
    std::fs::write(&paths[3], filmcraft_media::wav::write_wav16(&stereo, 2, 48_000)).unwrap();

    let (mut session, ()) = session_empty();
    let edit = session.state.active_sequence.unwrap();
    let imported = session.execute("file.import", json!({"paths": paths})).unwrap();
    let [a1, a2, b, rec]: [ItemId; 4] = serde_json::from_value(imported["items"].clone()).unwrap();
    for (item, angle) in [(a1, "A"), (a2, "A"), (b, "B")] {
        session.execute("metadata.set", json!({"item": item, "field": "Camera Angle", "value": angle})).unwrap();
    }
    // The cameras carry their own timecodes. Set the plain WAV's matching start in the editor.
    session.execute("clip.modifyTimecode", json!({"item": rec, "frame": 24_000})).unwrap();
    let items = [a1, b, a2, rec];
    let ungrouped = session.execute("clip.createMulticam", json!({"items": items, "method": "timecode"})).unwrap();
    let seq = session.project.sequence(ItemId(ungrouped["sequence"].as_u64().unwrap())).unwrap();
    assert_eq!(seq.video_tracks.len(), 3, "without grouping the restarted take is a third video angle");
    session.execute("edit.undo", json!({})).unwrap();

    let mut d = Driver::new(session);
    d.exec("project.select", json!({"items": items}));
    d.ok("ui.menu.invoke", json!({"id": "clip.createMulticam"}));
    d.frames(3);
    d.click("mcam.method.timecode");
    d.click("mcam.group.cameraAngle");
    d.click("mcam.audio.switch");
    d.click("mcam.ok");
    assert!(d.app().ui.sync_dialog.is_none(), "{}", d.app().ui.status);

    let session = &mut d.app().session;
    let source = session.state.project_selection[0];
    let seq = session.project.sequence(source).unwrap();
    let cameras = &seq.multicam.as_ref().unwrap().cameras;
    assert_eq!(cameras.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["A", "B", "recorder.wav"]);
    assert_eq!(seq.video_tracks.len(), 2);
    let takes: Vec<_> = seq.video_tracks[0].items.iter().map(|i| (i.item, seq.settings.frame_rate.frame_at(i.start))).collect();
    assert_eq!(takes, [(a1, 0), (a2, 8)]);
    assert_eq!(seq.video_tracks[1].items[0].item, b);
    assert_eq!(seq.audio_tracks[0].items[0].item, rec);

    session.execute("source.open", json!({"item": source})).unwrap();
    session.execute("source.overwrite", json!({})).unwrap();
    check_picture(session, 1, a1, 1);
    for frame in 4..8 {
        assert!(program(session, frame).chunks_exact(4).all(|px| px[..3] == [0, 0, 0]), "angle A has no picture at frame {frame}");
    }
    check_picture(session, 9, a2, 1);

    session.execute("multicam.audioFollowsVideo", json!({"enabled": true})).unwrap();
    for (frame, camera) in [(4, 2), (8, 1)] {
        session.execute("multicam.cutToCamera", json!({"frame": frame, "camera": camera})).unwrap();
    }
    let check_edit = |s: &Session| {
        for (frame, camera, source_frame) in [(3, a1, 3), (4, b, 4), (7, b, 7), (8, a2, 0)] {
            check_picture(s, frame, camera, source_frame);
        }
        check_recorder(s, rec);
    };
    check_edit(session);
    let file = dir.path().join("Cut.fcproj");
    session.execute("file.save", json!({"path": file})).unwrap();
    let mut reopened = Session::default();
    reopened.execute("file.open", json!({"path": file})).unwrap();
    reopened.execute("sequence.open", json!({"item": edit})).unwrap();
    assert_eq!(session.project.sequence(source), reopened.project.sequence(source));
    check_edit(&reopened);
}
