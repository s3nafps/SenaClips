use super::*;
use std::ffi::{c_char, c_void, CStr, CString};
type Handle = *mut c_void;
struct Reader {
    lib: libloading::Library,
    api: Handle,
    delete: unsafe extern "C" fn(Handle),
}
impl Drop for Reader {
    fn drop(&mut self) {
        unsafe { (self.delete)(self.api) }
    }
}
impl Reader {
    fn new() -> Result<Self> {
        #[cfg(windows)]
        let (dll, data) = (
            root().join("tesseract50.dll"),
            CString::new(root().join("tessdata").to_string_lossy().as_bytes())?,
        );
        #[cfg(not(windows))]
        let (dll, data) = (
            "libtesseract.so.5",
            CString::new(std::env::var("TESSDATA_PREFIX").unwrap_or_default())?,
        );
        // Tesseract's C API owns the instance and returns a separately allocated UTF-8 buffer.
        unsafe {
            let lib = libloading::Library::new(dll)?;
            let delete = *lib.get(b"TessBaseAPIDelete")?;
            let api = lib.get::<unsafe extern "C" fn() -> Handle>(b"TessBaseAPICreate")?();
            ensure!(!api.is_null(), "OCR allocation failed");
            let s = Self { lib, api, delete };
            let init = s
                .lib
                .get::<unsafe extern "C" fn(Handle, *const c_char, *const c_char) -> i32>(
                    b"TessBaseAPIInit3",
                )?;
            ensure!(
                init(api, data.as_ptr(), c"eng".as_ptr()) == 0,
                "Cannot load English OCR data"
            );
            s.lib
                .get::<unsafe extern "C" fn(Handle, i32)>(b"TessBaseAPISetPageSegMode")?(
                api, 11
            );
            Ok(s)
        }
    }
    fn text(&self, pixels: &[u8]) -> Result<String> {
        ensure!(pixels.len() == 800 * 300, "Incomplete OCR frame");
        unsafe {
            let release = self
                .lib
                .get::<unsafe extern "C" fn(*mut c_char)>(b"TessDeleteText")?;
            self.lib
                .get::<unsafe extern "C" fn(Handle, *const u8, i32, i32, i32, i32)>(
                    b"TessBaseAPISetImage",
                )?(self.api, pixels.as_ptr(), 800, 300, 1, 800);
            let ptr = self
                .lib
                .get::<unsafe extern "C" fn(Handle) -> *mut c_char>(b"TessBaseAPIGetUTF8Text")?(
                self.api,
            );
            ensure!(!ptr.is_null(), "OCR failed");
            let text = CStr::from_ptr(ptr).to_string_lossy().to_lowercase();
            release(ptr);
            Ok(text)
        }
    }
}
pub fn evidence(text: &str, player: &str) -> (u8, &'static str) {
    if [
        "winner winner chicken dinner",
        "round won",
        "round win",
        "you win",
        "victory",
    ]
    .iter()
    .any(|s| text.contains(s))
    {
        return (25, "Victory text");
    }
    if ["you killed", "you eliminated", "you knocked"]
        .iter()
        .any(|s| text.contains(s))
    {
        return (25, "Combat notification");
    }
    if player
        .split(',')
        .map(|s| s.trim().to_lowercase())
        .any(|name| {
            name.len() >= 3
                && text
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|v| v == name)
        })
    {
        return (16, "Player visible");
    }
    (0, "")
}
fn sample(
    j: &Job,
    p: &Project,
    file: &Path,
    rate: usize,
    audio: bool,
    len: f64,
) -> Result<Vec<f64>> {
    let mut c = j.ff(p);
    if !audio && p.nvenc && cfg!(windows) {
        c.args(["-hwaccel", "auto"]);
    }
    c.arg("-i").arg(file);
    let size = if audio { 8000 / rate } else { 160 * 90 };
    if audio {
        c.args([
            "-map",
            &format!("0:a:{}", p.track),
            "-vn",
            "-ac",
            "1",
            "-ar",
            "8000",
            "-f",
            "u8",
            "-",
        ]);
    } else {
        c.args([
            "-an",
            "-vf",
            &format!("fps={rate},scale=160:90:flags=fast_bilinear,format=gray"),
            "-f",
            "rawvideo",
            "-",
        ]);
    }
    let mut prev = vec![];
    let mut frame = Vec::<u8>::with_capacity(size);
    let mut vals = vec![];
    j.run(&mut c, |mut b| {
        while !b.is_empty() {
            let n = b.len().min(size - frame.len());
            frame.extend_from_slice(&b[..n]);
            b = &b[n..];
            if frame.len() == size {
                let score = if audio {
                    (frame
                        .iter()
                        .map(|&v| (v as f64 - 128.).powi(2))
                        .sum::<f64>()
                        / size as f64)
                        .sqrt()
                } else {
                    frame
                        .iter()
                        .zip(&prev)
                        .map(|(&a, &b)| a.abs_diff(b) as f64)
                        .sum::<f64>()
                        / size as f64
                };
                vals.push(score);
                std::mem::swap(&mut prev, &mut frame);
                frame.clear();
                if vals.len() % (rate * 10) == 0 {
                    j.msg(format!(
                        "{} scan · {:.0}%",
                        if audio { "Audio" } else { "Motion" },
                        vals.len() as f64 * 100. / rate as f64 / len
                    ));
                }
            }
        }
    })?;
    Ok(vals)
}
fn strength(v: &[f64], i: usize, floor: f64) -> f64 {
    if i >= v.len() {
        return 0.;
    }
    let near = &v[i.saturating_sub(40)..(i + 41).min(v.len())];
    let avg = near.iter().sum::<f64>() / near.len() as f64;
    let dev = (near.iter().map(|x| (x - avg).powi(2)).sum::<f64>() / near.len() as f64).sqrt();
    ((v[i] - avg) / (dev + floor) * 0.32 + v[i] / (floor * 30.)).clamp(0., 1.)
}
pub fn analyze(j: &Job, p: &Project) -> Result<Vec<Clip>> {
    let reader = if p.ocr { Some(Reader::new()?) } else { None };
    let mut result = vec![];
    for file in &p.files {
        j.msg(format!("Reading {}", file.display()));
        let (len, audio) = probe(j, file)?;
        let motion = match sample(j, p, file, 4, false, len) {
            Err(_) if p.nvenc && cfg!(windows) => {
                j.check()?;
                j.msg("Retrying software decode");
                let mut cpu = p.clone();
                cpu.nvenc = false;
                sample(j, &cpu, file, 4, false, len)?
            }
            v => v?,
        };
        let sound = if audio {
            sample(j, p, file, 4, true, len)?
        } else {
            vec![]
        };
        let mut ranked = vec![];
        for i in 0..motion.len() {
            let m = strength(&motion, i, 2.);
            let a = (i.saturating_sub(1)..=i + 1)
                .map(|k| strength(&sound, k, 1.))
                .fold(0., f64::max);
            let score = (m * 55. + a * 40. + m.min(a) * 5.) as u8;
            if score >= p.threshold.saturating_sub(15).max(8) {
                ranked.push((
                    score,
                    i as f64 / 4.,
                    if a > m { "Audio burst" } else { "High action" },
                ));
            }
        }
        ranked.sort_by_key(|x| std::cmp::Reverse(x.0));
        let mut candidates = Vec::<Clip>::new();
        for (score, t, event) in ranked {
            if candidates.iter().any(|v| (v.peak - t).abs() < 2.) {
                continue;
            }
            let mut extra = (0, "");
            if let Some(r) = &reader {
                j.msg(format!("Checking HUD · {t:.1}s"));
                let region = match p.game {
                    2 => "crop=iw*0.60:ih*0.40:iw*0.2:ih*0.42",
                    1 => "crop=iw*0.50:ih*0.40:iw*0.50:0",
                    0 | 8 => "crop=iw*0.45:ih*0.32:iw*0.55:0",
                    _ => "crop=iw*0.7:ih*0.5:iw*0.15:ih*0.2",
                };
                for dt in [0.4, 1.4] {
                    if t + dt >= len {
                        continue;
                    }
                    let pix = j.collect(
                        j.ff(p)
                            .args(["-ss", &(t + dt).to_string(), "-i"])
                            .arg(file)
                            .args([
                                "-vf",
                                &format!("{region},scale=800:300,format=gray,eq=contrast=1.4"),
                                "-frames:v",
                                "1",
                                "-f",
                                "rawvideo",
                                "-",
                            ]),
                    )?;
                    if !pix.is_empty() {
                        let hit = evidence(&r.text(&pix)?, &p.player);
                        if hit.0 > extra.0 {
                            extra = hit
                        }
                    }
                }
            }
            let (bonus, offset) = p.adjustment(event);
            candidates.push(Clip {
                file: file.clone(),
                duration: len,
                peak: t,
                start: (t - (p.before + offset).max(0.5)).max(0.),
                end: (t + (p.after + offset).max(0.5)).min(len),
                score: (score as i16 + extra.0 as i16 + bonus).clamp(0, 100) as u8,
                evidence: if extra.0 > 0 {
                    format!("{event} + {}", extra.1)
                } else {
                    event.into()
                },
                keep: true,
            });
            if candidates.len() >= p.count * 4 {
                break;
            }
        }
        candidates.sort_by_key(|c| std::cmp::Reverse(c.score));
        for c in candidates {
            if c.score >= p.threshold
                && !result
                    .iter()
                    .any(|v: &Clip| v.file == c.file && v.start < c.end && v.end > c.start)
            {
                result.push(c)
            }
        }
    }
    result.sort_by_key(|c| std::cmp::Reverse(c.score));
    result.truncate(p.count);
    Ok(result)
}
