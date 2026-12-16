use super::*;
pub fn generate(j: &Job, p: &Project, c: &Clip, dir: &Path, index: usize) -> Result<()> {
    if !p.captions || !probe(j, &c.file)?.1 {
        return Ok(());
    }
    j.msg(format!("Transcribing clip {index} on CPU"));
    let audio = dir.join("speech.wav");
    let prefix = format!("Speech-{index:02}");
    let srt = dir.join(format!("{prefix}.srt"));
    let result = (|| -> Result<()> {
        j.run(
            j.ff(p)
                .args([
                    "-ss",
                    &c.start.to_string(),
                    "-t",
                    &(c.end - c.start).to_string(),
                    "-i",
                ])
                .arg(&c.file)
                .args([
                    "-map",
                    &format!("0:a:{}", p.track),
                    "-ar",
                    "16000",
                    "-ac",
                    "1",
                    "-c:a",
                    "pcm_s16le",
                ])
                .arg(&audio),
            |_| {},
        )?;
        // Bound memory even for a long imported highlight. Skip silence before Whisper.
        let mut file = fs::File::open(&audio)?;
        let mut buf = [0u8; 6400];
        let mut voiced = 0;
        while let Ok(()) = file.read_exact(&mut buf) {
            let energy = buf
                .chunks_exact(2)
                .map(|v| i16::from_le_bytes([v[0], v[1]]) as f64)
                .map(|x| x * x)
                .sum::<f64>();
            if energy > 3200. * 150. * 150. {
                voiced += 1;
            }
            if voiced >= 2 {
                break;
            }
        }
        if voiced < 2 {
            return Ok(());
        }
        j.run(
            command("whisper-cli")
                .current_dir(root())
                .args([
                    "-m",
                    "ggml-tiny.bin",
                    "-l",
                    ["auto", "en", "fr", "ar"][p.language],
                    "-t",
                    &p.threads.to_string(),
                    "-ml",
                    "32",
                    "-sow",
                    "-osrt",
                    "-of",
                ])
                .arg(dir.join(&prefix))
                .arg("-f")
                .arg(&audio),
            |_| {},
        )?;
        if srt.metadata()?.len() > 0 {
            j.run(
                j.ff(p)
                    .arg("-i")
                    .arg(&srt)
                    .arg(dir.join(format!("{prefix}.ass"))),
                |_| {},
            )?;
            if p.burn {
                fs::copy(srt, dir.join("current.srt"))?;
            }
        }
        Ok(())
    })();
    let _ = fs::remove_file(audio);
    result
}
