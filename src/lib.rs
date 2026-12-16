use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
        Arc,
    },
    thread,
    time::Duration,
};
pub mod captions;
pub mod detect;
pub mod render;
pub const GAMES: [&str; 11] = [
    "Counter-Strike 2",
    "Rainbow Six Siege",
    "PUBG Battlegrounds",
    "Hunt Showdown 1896",
    "Escape from Tarkov",
    "Arena Breakout Infinite",
    "Warzone",
    "League of Legends",
    "Valorant",
    "Generic FPS",
    "Generic gameplay",
];
pub const STYLES: [&str; 6] = [
    "Clean competitive",
    "Viral shorts",
    "Cinematic",
    "Aggressive montage",
    "Funny moments",
    "Raw highlights",
];
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Clip {
    pub file: PathBuf,
    pub peak: f64,
    pub start: f64,
    pub end: f64,
    pub duration: f64,
    pub score: u8,
    pub evidence: String,
    pub keep: bool,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub captions: bool,
    pub burn: bool,
    pub language: usize,
    pub track: u8,
    pub version: u8,
    pub files: Vec<PathBuf>,
    pub clips: Vec<Clip>,
    pub game: usize,
    pub style: usize,
    pub player: String,
    pub output: PathBuf,
    pub nvenc: bool,
    pub threads: u8,
    pub count: usize,
    pub before: f64,
    pub after: f64,
    pub ocr: bool,
    pub vertical: bool,
    pub montage: bool,
    pub singles: bool,
    pub layout: usize,
    pub fps: u8,
    pub music: Option<PathBuf>,
    pub brand: String,
    pub threshold: u8,
    pub watch: Option<PathBuf>,
    pub pause_games: bool,
    pub feedback: Vec<(PathBuf, f64, String, u8)>,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            version: 1,
            captions: false,
            burn: true,
            language: 0,
            track: 0,
            files: vec![],
            clips: vec![],
            game: 0,
            style: 0,
            player: String::new(),
            output: std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join("Videos/SenaClips"),
            nvenc: true,
            threads: 4,
            count: 6,
            before: 6.,
            after: 4.,
            ocr: true,
            vertical: true,
            montage: true,
            singles: false,
            layout: 0,
            fps: 60,
            music: None,
            brand: String::new(),
            threshold: 24,
            watch: None,
            pause_games: false,
            feedback: vec![],
        }
    }
}
impl Project {
    pub fn adjustment(&self, event: &str) -> (i16, f64) {
        let mut weight = 0i16;
        let mut length = 0.;
        for (_, _, label, vote) in self.feedback.iter().rev().take(40) {
            if label.starts_with(event) {
                weight += match vote {
                    1 => 3,
                    2 => 1,
                    3 => -2,
                    4 => -4,
                    _ => 0,
                };
            }
            length += match vote {
                5 | 6 => 0.5,
                7 => -0.5,
                _ => 0.,
            };
        }
        (weight.clamp(-15, 15), f64::clamp(length, -3., 5.))
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        let tmp = path.with_extension(format!("{}.sena.tmp", std::process::id()));
        let mut f = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&tmp)?;
        f.write_all(&serde_json::to_vec_pretty(self)?)?;
        f.sync_all()?;
        drop(f);
        fs::rename(tmp, path)?;
        Ok(())
    }
    pub fn load(path: &Path) -> Result<Self> {
        let p: Self = serde_json::from_slice(&fs::read(path)?)?;
        ensure!(
            p.version == 1
                && p.language < 4
                && p.track < 8
                && p.feedback.iter().all(|r| r.3 < 8)
                && p.game < GAMES.len()
                && p.style < STYLES.len()
                && p.layout < 3
                && (1..=12).contains(&p.threads)
                && (1..=50).contains(&p.count)
                && matches!(p.fps, 30 | 60)
                && (0.5..=60.).contains(&p.before)
                && (0.5..=60.).contains(&p.after)
                && p.clips.iter().all(|c| c.start >= 0.
                    && c.end > c.start
                    && c.end <= c.duration
                    && p.files.contains(&c.file)),
            "Invalid project"
        );
        Ok(p)
    }
}
pub fn root() -> PathBuf {
    std::env::current_exe().unwrap().parent().unwrap().into()
}
pub fn command(name: &str) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new(root().join(format!("{name}.exe")));
        c.creation_flags(0x08000000);
        c
    }
    #[cfg(not(windows))]
    Command::new(name)
}
#[derive(Clone, Default)]
pub struct Job {
    pub cancel: Arc<AtomicBool>,
    pub pause: Arc<AtomicBool>,
    pub log: Option<Sender<String>>,
}
impl Job {
    pub fn msg(&self, s: impl Into<String>) {
        if let Some(tx) = &self.log {
            let _ = tx.send(s.into());
        }
    }
    pub fn check(&self) -> Result<()> {
        loop {
            ensure!(!self.cancel.load(Ordering::Relaxed), "Cancelled");
            if !self.pause.load(Ordering::Relaxed) {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(150));
        }
    }
    pub fn run(&self, c: &mut Command, mut feed: impl FnMut(&[u8])) -> Result<()> {
        self.check()?;
        let mut child = c
            .stdin(Stdio::null())
            .stderr(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .context("Cannot start media tool")?;
        let mut err = child.stderr.take().unwrap();
        let log = thread::spawn(move || {
            let mut s = Vec::new();
            let mut block = [0; 4096];
            while let Ok(n) = err.read(&mut block) {
                if n == 0 {
                    break;
                }
                if s.len() > 16384 {
                    s.drain(..8192);
                }
                s.extend_from_slice(&block[..n]);
            }
            s
        });
        let mut out = child.stdout.take().unwrap();
        let mut buf = [0; 32768];
        loop {
            if let Err(e) = self.check() {
                let _ = child.kill();
                let _ = child.wait();
                return Err(e);
            }
            let n = out.read(&mut buf)?;
            if n == 0 {
                break;
            }
            feed(&buf[..n]);
        }
        let status = child.wait()?;
        let msg = log.join().unwrap_or_default();
        ensure!(
            status.success(),
            "Media error {status}: {}",
            String::from_utf8_lossy(&msg)
        );
        Ok(())
    }
    pub fn collect(&self, c: &mut Command) -> Result<Vec<u8>> {
        let mut v = vec![];
        self.run(c, |b| v.extend_from_slice(b))?;
        Ok(v)
    }
    pub fn ff(&self, p: &Project) -> Command {
        let mut c = command("ffmpeg");
        c.args([
            "-nostdin",
            "-v",
            "error",
            "-filter_threads",
            "2",
            "-filter_complex_threads",
            "2",
            "-threads",
            &p.threads.to_string(),
        ]);
        c
    }
}
pub fn probe(j: &Job, path: &Path) -> Result<(f64, bool)> {
    ensure!(path.is_file(), "Missing {}", path.display());
    let data = j.collect(
        command("ffprobe")
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration:stream=codec_type",
                "-of",
                "json",
            ])
            .arg(path),
    )?;
    let value: serde_json::Value = serde_json::from_slice(&data)?;
    let streams = value["streams"].as_array().context("Missing streams")?;
    ensure!(
        streams.iter().any(|s| s["codec_type"] == "video"),
        "No video"
    );
    let duration: f64 = value["format"]["duration"]
        .as_str()
        .context("Unknown duration")?
        .parse()?;
    ensure!(duration.is_finite() && duration > 0., "Invalid duration");
    Ok((duration, streams.iter().any(|s| s["codec_type"] == "audio")))
}
