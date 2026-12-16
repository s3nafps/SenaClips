use senaclips::*;
use std::{fs, path::PathBuf, sync::atomic::Ordering};
fn fixture(audio: bool) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sena-{}-{audio}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    let f = d.join("gameplay.mp4");
    let mut cmd = command("ffmpeg");
    cmd.args(["-v","error","-y","-f","lavfi","-i","color=black:s=960x540:r=24:d=6,drawbox=color=white:t=fill:enable='between(t,2,3)',drawtext=text=SENAFPS:fontsize=40:x=655:y=42:fontcolor=black:enable='between(t,2,3)'"]);
    if audio {
        cmd.args([
            "-f",
            "lavfi",
            "-i",
            "sine=d=6:f=700,volume='if(between(t,2,3),5,0)':eval=frame",
        ]);
    }
    assert!(cmd.arg(&f).status().unwrap().success());
    f
}
#[test]
fn pipeline() {
    let file = fixture(true);
    let j = Job::default();
    let mut p = Project {
        files: vec![file.clone()],
        output: file.parent().unwrap().into(),
        player: "senafps".into(),
        before: 0.6,
        after: 0.9,
        fps: 30,
        ..Default::default()
    };
    p.clips = detect::analyze(&j, &p).unwrap();
    dbg!(&p.clips);
    assert_eq!(p.clips.len(), 1);
    assert!((p.clips[0].peak - 2.).abs() < 0.45);
    assert!(p.clips[0].evidence.contains("Player visible"));
    let saved = p.output.join("test.json");
    p.save(&saved).unwrap();
    p.save(&saved).unwrap();
    let mut p = Project::load(&saved).unwrap();
    assert!(render::encoder(&j, &p, false));
    let mut second = p.clips[0].clone();
    second.file = fixture(false);
    p.clips.push(second);
    let dir = render::export(&j, &p, None).unwrap();
    for (name, len) in [
        ("Social-01.mp4", 1.5),
        ("Social-02.mp4", 1.5),
        ("Montage.mp4", 3.),
    ] {
        let path = dir.join(name);
        let (duration, audio) = probe(&j, &path).unwrap();
        assert!(audio && (duration - len).abs() < 0.12);
        let info = j
            .collect(
                command("ffprobe")
                    .args([
                        "-v",
                        "error",
                        "-select_streams",
                        "v",
                        "-show_entries",
                        "stream=width,height",
                        "-of",
                        "csv=p=0",
                    ])
                    .arg(&path),
            )
            .unwrap();
        assert_eq!(
            String::from_utf8(info).unwrap().trim(),
            if len > 2. { "1920,1080" } else { "1080,1920" }
        );
    }
    p.music = Some(file);
    for style in 0..6 {
        p.style = style;
        p.layout = style % 3;
        let out = render::export(&j, &p, Some(0)).unwrap();
        assert!(probe(&j, &out).unwrap().1);
    }
}
#[test]
fn errors() {
    let j = Job::default();
    assert!(probe(&j, &std::env::current_exe().unwrap()).is_err());
    j.cancel.store(true, Ordering::Relaxed);
    assert!(j.check().is_err());
    assert!(!render::encoder(&j, &Project::default(), true));
}
#[test]
fn notifications() {
    assert_eq!(detect::evidence("you knocked foo", "").0, 25);
    assert_eq!(detect::evidence("sena2", "sena").0, 0);
    assert_eq!(detect::evidence("sena", "other, sena").0, 16);
}
#[cfg(windows)]
#[test]
fn speech() {
    let dir = std::env::temp_dir().join(format!("speech-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let f = dir.join("voice.mp4");
    assert!(command("ffmpeg")
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "color=black:s=480x270:d=11",
            "-i"
        ])
        .arg(
            std::env::var("TEST_SPEECH")
                .expect("Set TEST_SPEECH to the whisper.cpp samples/jfk.wav path")
        )
        .arg(&f)
        .status()
        .unwrap()
        .success());
    let p = Project {
        captions: true,
        brand: "Sena".into(),
        output: dir,
        files: vec![f.clone()],
        clips: vec![Clip {
            file: f,
            peak: 3.,
            start: 0.,
            end: 10.5,
            duration: 11.,
            keep: true,
            score: 0,
            evidence: String::new(),
        }],
        ..Default::default()
    };
    let path = render::export(&Job::default(), &p, Some(0)).unwrap();
    assert!(fs::read_to_string(path.with_file_name("Speech-01.srt"))
        .unwrap()
        .to_lowercase()
        .contains("country"));
    assert!(path.with_file_name("Speech-01.ass").is_file());
    assert!(probe(&Job::default(), &path).unwrap().0 > 10.);
}
