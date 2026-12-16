use super::*;
pub fn encoder(j: &Job, p: &Project, gpu: bool) -> bool {
    j.run(
        j.ff(p).args([
            "-f",
            "lavfi",
            "-i",
            "color=s=640x360:r=30",
            "-frames:v",
            "4",
            "-c:v",
            if gpu { "h264_nvenc" } else { "libx264" },
            "-f",
            "null",
            "-",
        ]),
        |_| {},
    )
    .is_ok()
}
fn filters(p: &Project, vertical: bool, preview: bool, len: f64) -> String {
    let (w, h) = match (vertical, preview) {
        (true, true) => (360, 640),
        (true, false) => (1080, 1920),
        (false, true) => (640, 360),
        _ => (1920, 1080),
    };
    let fit = format!("scale={w}:{h}:force_original_aspect_ratio=decrease:force_divisible_by=2");
    let fill = format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h}");
    let layout=match (vertical,p.layout){
(true,0)=>format!("split=2[a][b];[a]{fill},gblur=sigma=28,eq=brightness=-0.23[bg];[b]{fit}[fg];[bg][fg]overlay=(W-w)/2:(H-h)/2"),
(true,1)=>fill,
_=>format!("{fit},pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:black")};
    let fx = match p.style {
        1 => ",eq=contrast=1.08:saturation=1.25,unsharp=5:5:0.6",
        2 => ",eq=contrast=1.09:saturation=0.84,colorbalance=bs=0.07:rh=0.05",
        3 => ",eq=contrast=1.13:saturation=1.18,unsharp=5:5:1",
        4 => ",eq=brightness=0.035:saturation=1.32",
        _ => "",
    };
    let mut s = format!(
        "[0:v:0]fps={},{}{},setsar=1,format=yuv420p",
        if preview { 30 } else { p.fps },
        layout,
        fx
    );
    if p.style != 5 {
        let d = (len / 4.).min(if p.style == 2 { 0.45 } else { 0.10 });
        s += &format!(",fade=in:d={d},fade=out:st={}:d={d}", len - d);
    }
    let brand: String = p
        .brand
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || " _-".contains(*c))
        .take(40)
        .collect();
    if !brand.is_empty() {
        s+=&format!(",drawtext=fontfile=font.ttf:text='{brand}':fontcolor=white:fontsize={}:x=w-tw-28:y=h-th-50:borderw=2",w/32)
    }
    s + "[v]"
}
fn one(
    j: &Job,
    p: &Project,
    c: &Clip,
    vertical: bool,
    preview: bool,
    gpu: bool,
    out: &Path,
) -> Result<()> {
    let (_, audio) = probe(j, &c.file)?;
    let len = c.end - c.start;
    let mut cmd = j.ff(p);
    cmd.args([
        "-y",
        "-ss",
        &c.start.to_string(),
        "-t",
        &len.to_string(),
        "-i",
    ])
    .arg(&c.file);
    if !audio {
        cmd.args(["-f", "lavfi", "-i", "anullsrc=r=48000:cl=stereo"]);
    }
    let mut graph = filters(p, vertical, preview, len);
    let work = out.parent().unwrap();
    if work.join("current.srt").exists() {
        graph=graph.replace("[v]",",subtitles=current.srt:fontsdir=.:force_style='FontName=DejaVu Sans,FontSize=16,Bold=1,Outline=2,MarginV=38'[v]");
    }
    if audio {
        graph += &format!(";[0:a:{}]", p.track)
    } else {
        graph += ";[1:a:0]"
    }
    graph += "aresample=48000:async=1:first_pts=0,aformat=channel_layouts=stereo,apad";
    if p.style != 5 {
        graph += ",acompressor=threshold=0.18:ratio=2:makeup=1.3,alimiter=limit=0.94";
    }
    if let Some(music) = &p.music {
        cmd.args(["-stream_loop", "-1", "-i"]).arg(music);
        graph += &format!(
            "[src];[{}:a:0]volume=0.16[m];[src][m]amix=inputs=2:normalize=0,alimiter",
            if audio { 1 } else { 2 }
        );
    }
    graph += "[a]";
    cmd.current_dir(work).args([
        "-filter_complex",
        &graph,
        "-map",
        "[v]",
        "-map",
        "[a]",
        "-t",
        &len.to_string(),
        "-c:a",
        "aac",
        "-b:a",
        "192k",
        "-ar",
        "48000",
    ]);
    if gpu {
        cmd.args([
            "-c:v",
            "h264_nvenc",
            "-preset",
            "p4",
            "-rc",
            "vbr",
            "-cq",
            "19",
            "-b:v",
            "0",
        ]);
    } else {
        cmd.args([
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "19",
            "-threads",
            &p.threads.to_string(),
        ]);
    }
    cmd.args([
        "-movflags",
        "+faststart",
        "-progress",
        "pipe:1",
        "-stats_period",
        "0.1",
    ])
    .arg(out);
    j.run(&mut cmd, |_| {})
}
pub fn export(j: &Job, p: &Project, preview: Option<usize>) -> Result<PathBuf> {
    ensure!(p.vertical || p.montage || p.singles, "Choose an output");
    let clips: Vec<_> = p
        .clips
        .iter()
        .enumerate()
        .filter(|(i, c)| preview.map_or(c.keep, |n| n == *i))
        .map(|(_, c)| c)
        .collect();
    ensure!(!clips.is_empty(), "Choose a clip first");
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis();
    let base = if preview.is_some() {
        std::env::temp_dir()
    } else {
        p.output.clone()
    };
    fs::create_dir_all(&base)?;
    ensure!(
        fs2::available_space(&base)? > 100_000_000,
        "Less than 100 MB free"
    );
    let dir = base.join(format!("Sena-{stamp}"));
    fs::create_dir(&dir)?;
    let font = dir.join("font.ttf");
    if p.captions || !p.brand.is_empty() {
        fs::copy(root().join("font.ttf"), &font)?;
    }
    let mut gpu = p.nvenc && encoder(j, p, true);
    let mut list = String::new();
    let mut notes = format!("{} | {} highlights\n", p.player, GAMES[p.game]);
    for (i, c) in clips.iter().enumerate() {
        notes += &format!("{} · {:.1}s · {}\n", i + 1, c.peak, c.evidence);
        captions::generate(j, p, c, &dir, i + 1)?;
        for vertical in [true, false] {
            if (vertical && !p.vertical) || (!vertical && !p.montage && !p.singles) {
                continue;
            }
            let name = format!(
                "{}-{:02}.mp4",
                if vertical { "Social" } else { "Clip" },
                i + 1
            );
            let path = dir.join(&name);
            let tmp = dir.join("rendering.mp4");
            j.msg(format!(
                "{} · {} / {} · {}",
                name,
                i + 1,
                clips.len(),
                if gpu { "NVENC" } else { "CPU" }
            ));
            if let Err(e) = one(j, p, c, vertical, preview.is_some(), gpu, &tmp) {
                j.check()?;
                if !gpu {
                    return Err(e);
                }
                gpu = false;
                j.msg("NVENC failed · retrying on CPU");
                one(j, p, c, vertical, preview.is_some(), false, &tmp)?;
            }
            fs::rename(tmp, &path)?;
            if preview.is_some() {
                let _ = fs::remove_file(&font);
                let _ = fs::remove_file(dir.join("current.srt"));
                return Ok(path);
            }
            if !vertical {
                list += &format!("file '{name}'\n");
            }
        }
        let _ = fs::remove_file(dir.join("current.srt"));
        let thumb = dir.join(format!("Cover-{:02}.jpg", i + 1));
        j.run(
            j.ff(p)
                .args(["-ss", &c.peak.to_string(), "-i"])
                .arg(&c.file)
                .args(["-frames:v", "1", "-q:v", "2"])
                .arg(thumb),
            |_| {},
        )?;
    }
    let _ = fs::remove_file(font);
    if p.montage {
        j.msg("Joining montage");
        fs::write(dir.join("clips.txt"), &list)?;
        j.run(
            j.ff(p).current_dir(&dir).args([
                "-f",
                "concat",
                "-safe",
                "1",
                "-i",
                "clips.txt",
                "-c",
                "copy",
                "-movflags",
                "+faststart",
                "Montage.mp4",
            ]),
            |_| {},
        )?;
        if !p.singles {
            for i in 1..=clips.len() {
                fs::remove_file(dir.join(format!("Clip-{i:02}.mp4")))?;
            }
        }
        fs::remove_file(dir.join("clips.txt"))?;
    }
    fs::write(
        dir.join("Post.txt"),
        notes + "\n#gaming #highlights #shorts",
    )?;
    Ok(dir)
}
