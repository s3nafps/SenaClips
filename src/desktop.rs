use eframe::egui::{self as eg, Color32, RichText};
use rfd::FileDialog;
use senaclips::*;
use std::{
    fs,
    os::windows::process::CommandExt,
    path::PathBuf,
    process::Command,
    sync::{
        atomic::Ordering,
        mpsc::{channel, Receiver},
    },
    thread,
    time::Duration,
};
const LIME: Color32 = Color32::from_rgb(184, 239, 101);
const MUTED: Color32 = Color32::from_rgb(149, 162, 177);
fn label(ui: &mut eg::Ui, t: &str) {
    ui.add_space(7.);
    ui.label(RichText::new(t).small().strong().color(MUTED));
}
fn primary(ui: &mut eg::Ui, t: &str) -> bool {
    ui.add_sized(
        [ui.available_width(), 40.],
        eg::Button::new(RichText::new(t).strong().color(Color32::BLACK)).fill(LIME),
    )
    .clicked()
}
fn pick(ui: &mut eg::Ui, title: &str, index: &mut usize, options: &[&str]) {
    label(ui, title);
    eg::ComboBox::from_id_salt(title)
        .width(ui.available_width())
        .show_index(ui, index, options.len(), |i| options[i]);
}
fn system() -> PathBuf {
    PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
        .join("System32")
}
fn tool(name: &str, args: &[&str]) -> String {
    Command::new(system().join(name))
        .creation_flags(0x08000000)
        .args(args)
        .output()
        .ok()
        .filter(|v| v.status.success())
        .map(|v| String::from_utf8_lossy(&v.stdout).trim().to_lowercase())
        .unwrap_or_default()
}
fn open(path: PathBuf) {
    let _ = Command::new(system().parent().unwrap().join("explorer.exe"))
        .arg(path)
        .spawn();
}
fn valid(f: &std::path::Path) -> bool {
    f.is_file()
        && matches!(
            f.extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase()
                .as_str(),
            "mp4" | "mov" | "mkv" | "avi" | "webm" | "m4v" | "ts"
        )
}
enum Done {
    Clips(Vec<Clip>),
    Output(PathBuf),
    Test(String),
}
type Finish = anyhow::Result<Done>;
struct App {
    p: Project,
    session: PathBuf,
    status: String,
    hardware: String,
    live: Receiver<(String, bool)>,
    gaming: bool,
    paused: bool,
    job: Job,
    logs: Receiver<String>,
    work: Option<Receiver<Finish>>,
    setup: bool,
    encoder: String,
    thumbs: Vec<Option<eg::TextureHandle>>,
    images: Receiver<(usize, eg::ColorImage)>,
    marker: f64,
    last_save: Vec<u8>,
    last_watch: std::time::Instant,
}
impl App {
    fn add(&mut self, files: Vec<PathBuf>) {
        for f in files {
            if valid(&f) && !self.p.files.contains(&f) {
                self.p.files.push(f)
            }
        }
    }
    fn start(&mut self, f: impl FnOnce(&Job, &Project) -> Finish + Send + 'static) {
        if self.work.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.work = Some(rx);
        let (log, logs) = channel();
        self.logs = logs;
        self.paused = false;
        self.job = Job {
            log: Some(log),
            ..Default::default()
        };
        let j = self.job.clone();
        let p = self.p.clone();
        self.status = "Working…".into();
        thread::spawn(move || {
            let _ = tx.send(f(&j, &p));
        });
    }
    fn test(&mut self) {
        self.start(|j, p| {
            let gpu = render::encoder(j, p, true);
            anyhow::ensure!(
                render::encoder(j, p, false),
                "CPU test failed. Check FFmpeg installation."
            );
            Ok(Done::Test(
                if gpu {
                    "NVENC + CPU verified"
                } else {
                    "CPU verified · NVENC unavailable"
                }
                .into(),
            ))
        });
    }
    fn refresh(&mut self) {
        let (tx, rx) = channel();
        self.images = rx;
        self.thumbs = vec![None; self.p.clips.len()];
        let p = self.p.clone();
        thread::spawn(move || {
            let j = Job::default();
            for (i, c) in p.clips.iter().enumerate() {
                if !valid(&c.file) {
                    continue;
                }
                if let Ok(b) = j.collect(
                    j.ff(&p)
                        .args(["-ss", &c.peak.to_string(), "-i"])
                        .arg(&c.file)
                        .args([
                            "-frames:v",
                            "1",
                            "-vf",
                            "scale=256:144",
                            "-f",
                            "image2pipe",
                            "-vcodec",
                            "mjpeg",
                            "-",
                        ]),
                ) {
                    if let Ok(im) = image::load_from_memory(&b) {
                        let rgb = im.to_rgb8();
                        if tx
                            .send((i, eg::ColorImage::from_rgb([256, 144], &rgb)))
                            .is_err()
                        {
                            break;
                        }
                    }
                }
            }
        });
    }
    fn poll(&mut self, ctx: &eg::Context) {
        while let Ok((i, img)) = self.images.try_recv() {
            if let Some(t) = self.thumbs.get_mut(i) {
                *t = Some(ctx.load_texture(format!("shot{i}"), img, Default::default()));
            }
        }
        while let Ok((h, g)) = self.live.try_recv() {
            self.hardware = h;
            self.gaming = g
        }
        self.job.pause.store(
            self.paused || (self.gaming && self.p.pause_games),
            Ordering::Relaxed,
        );
        while let Ok(s) = self.logs.try_recv() {
            self.status = s
        }
        if let Some(rx) = &self.work {
            let result = match rx.try_recv() {
                Ok(v) => Some(v),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    Some(Err(anyhow::anyhow!("Worker stopped")))
                }
                _ => None,
            };
            if let Some(r) = result {
                self.work = None;
                self.status = match r {
                    Ok(Done::Clips(clips)) => {
                        self.p.clips = clips;
                        self.refresh();
                        if self.p.clips.is_empty() {
                            "No peaks above threshold. Lower the score or use full clips.".into()
                        } else {
                            format!("{} moments ready for review", self.p.clips.len())
                        }
                    }
                    Ok(Done::Output(path)) => {
                        let s = path.display().to_string();
                        open(path);
                        s
                    }
                    Ok(Done::Test(t)) => {
                        self.encoder = t.clone();
                        t
                    }
                    Err(e) => format!("{e:#}"),
                };
            }
        }
        if self.work.is_none() && self.last_watch.elapsed().as_secs() >= 5 {
            self.last_watch = std::time::Instant::now();
            if let Some(dir) = &self.p.watch {
                if let Ok(files) = fs::read_dir(dir) {
                    self.add(files.flatten().map(|f| f.path()).collect())
                }
            }
        }
        let data = serde_json::to_vec(&self.p).unwrap();
        if self.last_save != data {
            match self.p.save(&self.session) {
                Ok(()) => self.last_save = data,
                Err(e) => self.status = format!("Autosave: {e}"),
            }
        }
        ctx.request_repaint_after(Duration::from_millis(250));
    }
    fn settings(&mut self, ui: &mut eg::Ui) {
        let p = &mut self.p;
        pick(ui, "GAME", &mut p.game, &GAMES);
        label(ui, "PLAYER  /  ALIASES");
        ui.add(
            eg::TextEdit::singleline(&mut p.player)
                .hint_text("Name, alternate name")
                .desired_width(f32::INFINITY),
        );
        pick(ui, "EDITING STYLE", &mut p.style, &STYLES);
        label(ui, "OUTPUTS");
        ui.checkbox(&mut p.vertical, "TikTok · Shorts · Reels  /  9:16");
        ui.checkbox(&mut p.montage, "YouTube montage  /  16:9");
        ui.checkbox(&mut p.singles, "Individual clips  /  16:9");
        if p.vertical {
            pick(
                ui,
                "VERTICAL FRAMING",
                &mut p.layout,
                &["Full HUD · blur", "Center crop", "Full HUD · black"],
            );
        }
        ui.horizontal(|ui| {
            ui.selectable_value(&mut p.fps, 30, "30 fps");
            ui.selectable_value(&mut p.fps, 60, "60 fps");
        });
        ui.checkbox(&mut p.nvenc, "Prefer NVIDIA NVENC");
        ui.checkbox(&mut p.ocr, "Read HUD text offline");
        ui.collapsing("Detection & performance", |ui| {
            ui.add(eg::Slider::new(&mut p.count, 1..=30).text("moments"));
            ui.add(eg::Slider::new(&mut p.threshold, 8..=95).text("min score"));
            ui.add(eg::Slider::new(&mut p.before, 0.5..=30.).text("sec before"));
            ui.add(eg::Slider::new(&mut p.after, 0.5..=30.).text("sec after"));
            ui.add(eg::Slider::new(&mut p.threads, 1..=12).text("threads"));
            ui.checkbox(&mut p.pause_games, "Pause for CS2, Siege or PUBG");
        });
        ui.collapsing("Speech & audio track", |ui| {
            ui.add(eg::Slider::new(&mut p.track, 0..=7).text("audio stream (0 = first)"));
            ui.checkbox(&mut p.captions, "Whisper Tiny · SRT + ASS");
            if p.captions {
                pick(
                    ui,
                    "SPEECH",
                    &mut p.language,
                    &["Automatic", "English", "French", "Arabic"],
                );
                ui.checkbox(&mut p.burn, "Burn into video");
                ui.small("Use a voice track. Check for transcription errors before sharing.");
            }
        });
        ui.collapsing("Branding & music", |ui| {
            ui.add(eg::TextEdit::singleline(&mut p.brand).hint_text("Watermark · Latin letters"));
            if ui.button("Choose local music").clicked() {
                if let Some(f) = FileDialog::new()
                    .add_filter("Audio", &["mp3", "m4a", "wav", "flac"])
                    .pick_file()
                {
                    p.music = Some(f)
                }
            }
            if let Some(f) = &p.music {
                ui.label(f.file_name().unwrap_or_default().to_string_lossy());
                if ui.button("Remove music").clicked() {
                    p.music = None;
                }
            }
        });
        label(ui, "EXPORT FOLDER");
        ui.small(p.output.display().to_string());
        if ui.button("Change folder").clicked() {
            if let Some(d) = FileDialog::new().pick_folder() {
                p.output = d;
            }
        }
        if let Some(f) = &p.watch {
            ui.small(format!("Watching {}", f.display()));
            if ui.button("Stop watching").clicked() {
                p.watch = None
            }
        } else if ui.button("Watch recording folder").clicked() {
            p.watch = FileDialog::new().pick_folder()
        }
    }
    fn library(&mut self, ui: &mut eg::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Recordings");
            ui.label(format!("{}", self.p.files.len()));
            if ui.button("+  Import").clicked() {
                if let Some(files) = FileDialog::new()
                    .add_filter(
                        "Recordings",
                        &["mp4", "mov", "mkv", "webm", "avi", "m4v", "ts"],
                    )
                    .pick_files()
                {
                    self.add(files)
                }
            }
            if !self.p.files.is_empty() && ui.button("Use full clips").clicked() {
                self.start(|j, p| {
                    let mut clips = vec![];
                    for file in &p.files {
                        let (duration, _) = probe(j, file)?;
                        clips.push(Clip {
                            file: file.clone(),
                            start: 0.,
                            end: duration,
                            duration,
                            peak: duration / 2.,
                            score: 0,
                            evidence: "Full recording".into(),
                            keep: true,
                        });
                    }
                    Ok(Done::Clips(clips))
                })
            }
        });
        if self.p.files.is_empty() {
            ui.add_space(28.);
            ui.vertical_centered(|ui| {
                ui.heading("Drop your gameplay here");
                ui.label("Steam MP4 exports, OBS recordings or a set of short clips");
            });
            ui.add_space(28.);
        }
        let mut mark = None;
        if !self.p.files.is_empty() {
            ui.horizontal(|ui| {
                ui.small("Missed moment?");
                ui.add(
                    eg::DragValue::new(&mut self.marker)
                        .range(0.0..=86400.)
                        .suffix(" sec"),
                );
                ui.small("Choose + beside a recording");
            });
        }
        let mut remove = None;
        eg::ScrollArea::vertical()
            .id_salt("sources")
            .max_height(106.)
            .show(ui, |ui| {
                for (i, f) in self.p.files.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.small_button("+").clicked() {
                            mark = Some(f.clone());
                        }
                        if ui.small_button("×").clicked() {
                            remove = Some(i)
                        }
                        ui.label(f.file_name().unwrap_or_default().to_string_lossy())
                            .on_hover_text(f.display().to_string());
                    });
                }
            });
        if let Some(file) = mark {
            let t = self.marker;
            self.start(move |j, p| {
                let (duration, _) = probe(j, &file)?;
                anyhow::ensure!(t < duration, "Timestamp outside recording");
                let mut clips = p.clips.clone();
                clips.push(Clip {
                    file,
                    peak: t,
                    start: (t - p.before).max(0.),
                    end: (t + p.after).min(duration),
                    duration,
                    score: 0,
                    evidence: "Manual".into(),
                    keep: true,
                });
                Ok(Done::Clips(clips))
            });
        }
        if let Some(i) = remove {
            let f = self.p.files.remove(i);
            self.p.clips.retain(|c| c.file != f);
            self.refresh()
        }
        ui.add_space(12.);
        ui.add_enabled_ui(!self.p.files.is_empty(), |ui| {
            if primary(ui, "Generate Highlights") {
                self.start(|j, p| Ok(Done::Clips(detect::analyze(j, p)?)))
            }
        });
        ui.add_space(12.);
        ui.horizontal(|ui| {
            ui.heading("Review");
            ui.label(format!(
                "{} selected",
                self.p.clips.iter().filter(|c| c.keep).count()
            ));
            ui.small("Preview opens in your video player");
        });
        let mut preview = None;
        let feedback = &mut self.p.feedback;
        if !feedback.is_empty()
            && ui
                .small_button(format!("Reset {} ratings", feedback.len()))
                .clicked()
        {
            feedback.clear();
        }
        eg::ScrollArea::vertical().id_salt("review").show(ui, |ui| {
            for (i, c) in self.p.clips.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    eg::Frame::group(ui.style())
                        .fill(Color32::from_rgb(30, 35, 41))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut c.keep, "");
                                if let Some(Some(t)) = self.thumbs.get(i) {
                                    ui.image((t.id(), eg::vec2(144., 81.)));
                                }
                                ui.vertical(|ui| {
                                    ui.horizontal(|ui| {
                                        if c.score > 0 {
                                            ui.colored_label(LIME, format!("{} / 100", c.score));
                                        }
                                        ui.strong(&c.evidence);
                                        let opts = [
                                            "Rate",
                                            "Excellent",
                                            "Good",
                                            "Not interesting",
                                            "False detection",
                                            "Missing context",
                                            "Too short",
                                            "Too long",
                                        ];
                                        let mut v = feedback
                                            .iter()
                                            .find(|r| r.0 == c.file && r.1 == c.peak)
                                            .map(|r| r.3 as usize)
                                            .unwrap_or(0);
                                        if eg::ComboBox::from_id_salt("rate")
                                            .width(96.)
                                            .show_index(ui, &mut v, opts.len(), |n| opts[n])
                                            .changed()
                                        {
                                            feedback.retain(|r| r.0 != c.file || r.1 != c.peak);
                                            if v > 0 {
                                                feedback.push((
                                                    c.file.clone(),
                                                    c.peak,
                                                    c.evidence.clone(),
                                                    v as u8,
                                                ));
                                            }
                                            if v == 3 || v == 4 {
                                                c.keep = false
                                            }
                                        }
                                    });
                                    ui.small(format!(
                                        "{}  ·  {:.1}s",
                                        c.file.file_name().unwrap_or_default().to_string_lossy(),
                                        c.peak
                                    ));
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            eg::DragValue::new(&mut c.start)
                                                .speed(0.1)
                                                .range(0.0..=(c.end - 0.1).max(0.))
                                                .prefix("In ")
                                                .suffix("s"),
                                        );
                                        ui.add(
                                            eg::DragValue::new(&mut c.end)
                                                .speed(0.1)
                                                .range((c.start + 0.1).min(c.duration)..=c.duration)
                                                .prefix("Out ")
                                                .suffix("s"),
                                        );
                                        if ui.button("Preview").clicked() {
                                            preview = Some(i)
                                        }
                                    });
                                });
                            });
                        });
                });
            }
        });
        if let Some(i) = preview {
            self.start(move |j, p| Ok(Done::Output(render::export(j, p, Some(i))?)))
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &eg::Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        let busy = self.work.is_some();
        if !busy {
            self.add(ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect()
            }));
        }
        eg::TopBottomPanel::top("title").show(ctx, |ui| {
            ui.add_space(7.);
            ui.horizontal(|ui| {
                ui.label(RichText::new("SENA / CLIPS").size(21.).strong().color(LIME));
                ui.separator();
                ui.add_enabled_ui(!busy, |ui| {
                    if ui.button("New").clicked() {
                        self.p.files.clear();
                        self.p.clips.clear();
                        self.p.watch = None;
                        self.refresh()
                    }
                    if ui.button("Open").clicked() {
                        if let Some(f) = FileDialog::new()
                            .add_filter("Project", &["sena"])
                            .pick_file()
                        {
                            match Project::load(&f) {
                                Ok(p) => {
                                    self.p = p;
                                    self.refresh()
                                }
                                Err(e) => self.status = e.to_string(),
                            }
                        }
                    }
                    if ui.button("Save as").clicked() {
                        if let Some(f) = FileDialog::new()
                            .set_file_name("Highlights.sena")
                            .save_file()
                        {
                            self.status = match self.p.save(&f) {
                                Ok(()) => "Project saved".into(),
                                Err(e) => e.to_string(),
                            }
                        }
                    }
                    if ui.button("Setup").clicked() {
                        self.setup = true;
                        self.test();
                    }
                });
                ui.small(&self.hardware);
            });
            ui.add_space(7.);
        });
        eg::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if busy {
                    ui.spinner();
                    if ui
                        .button(if self.paused { "Resume" } else { "Pause" })
                        .clicked()
                    {
                        self.paused = !self.paused
                    }
                    if ui.button("Cancel").clicked() {
                        self.job.cancel.store(true, Ordering::Relaxed);
                    }
                    if self.job.pause.load(Ordering::Relaxed) {
                        ui.colored_label(LIME, "Paused");
                    }
                }
                ui.add(eg::Label::new(&self.status).truncate())
                    .on_hover_text(&self.status);
            });
        });
        eg::SidePanel::left("options")
            .exact_width(280.)
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    eg::ScrollArea::vertical().show(ui, |ui| self.settings(ui));
                });
            });
        eg::TopBottomPanel::bottom("deliver").show(ctx, |ui| {
            ui.add_enabled_ui(!busy && self.p.clips.iter().any(|c| c.keep), |ui| {
                if primary(ui, "Export selected videos") {
                    self.start(|j, p| Ok(Done::Output(render::export(j, p, None)?)))
                }
            });
        });
        eg::CentralPanel::default().show(ctx, |ui| {
            ui.add_enabled_ui(!busy, |ui| self.library(ui));
        });
        if self.setup {
            eg::Window::new("Welcome to SenaClips")
                .anchor(eg::Align2::CENTER_CENTER, [0., 0.])
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.heading("Prepare your first edit");
                    ui.label(&self.hardware);
                    ui.label(&self.encoder);
                    ui.label(format!(
                        "{} logical CPUs · start with 4 encoding threads",
                        thread::available_parallelism().map_or(1, usize::from)
                    ));
                    pick(ui, "DEFAULT GAME", &mut self.p.game, &GAMES);
                    label(ui, "PLAYER NAME");
                    ui.text_edit_singleline(&mut self.p.player);
                    ui.label(self.p.output.display().to_string());
                    if let Some(free) = self
                        .p
                        .output
                        .ancestors()
                        .find_map(|d| fs2::available_space(d).ok())
                    {
                        ui.label(format!("{:.1} GB free", free as f64 / 1e9));
                    }
                    if ui.button("Select export folder").clicked() {
                        if let Some(d) = FileDialog::new().pick_folder() {
                            self.p.output = d;
                        }
                    }
                    if primary(ui, "Continue") {
                        self.setup = false
                    }
                });
        }
    }
}
impl Drop for App {
    fn drop(&mut self) {
        self.job.cancel.store(true, Ordering::Relaxed);
        let _ = self.p.save(&self.session);
    }
}
pub fn run() -> eframe::Result<()> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap()).join("SenaClipsData");
    let _ = fs::create_dir_all(&dir);
    let session = dir.join("session.json");
    let setup = !session.exists();
    let p = Project::load(&session).unwrap_or_default();
    let (tx, live) = channel();
    thread::spawn(move || loop {
        let gpu = tool(
            "nvidia-smi.exe",
            &["--query-gpu=name,memory.free", "--format=csv,noheader"],
        );
        let games = tool("tasklist.exe", &["/fo", "csv", "/nh"]);
        let active = [
            "cs2.exe",
            "rainbowsix.exe",
            "rainbowsix_dx11.exe",
            "tslgame.exe",
        ]
        .iter()
        .any(|g| games.contains(g));
        #[link(name = "kernel32")]
        extern "system" {
            fn GlobalMemoryStatusEx(data: *mut u64) -> i32;
        }
        let mut mem = [0u64; 8];
        mem[0] = 64;
        unsafe {
            GlobalMemoryStatusEx(mem.as_mut_ptr());
        }
        if tx
            .send((
                format!(
                    "{:.1} GB RAM free    {}",
                    mem[2] as f64 / 1e9,
                    if gpu.is_empty() {
                        "".into()
                    } else {
                        format!("{gpu} VRAM free")
                    }
                ),
                active,
            ))
            .is_err()
        {
            break;
        }
        thread::sleep(Duration::from_secs(4));
    });
    let mut a = App {
        p,
        session,
        status: "Ready · local processing".into(),
        hardware: String::new(),
        live,
        gaming: false,
        paused: false,
        job: Job::default(),
        logs: channel().1,
        work: None,
        setup,
        encoder: "Testing video encoders…".into(),
        thumbs: vec![],
        images: channel().1,
        marker: 0.,
        last_save: vec![],
        last_watch: std::time::Instant::now(),
    };
    a.refresh();
    a.test();
    let options = eframe::NativeOptions {
        viewport: eg::ViewportBuilder::default()
            .with_inner_size([1180., 790.])
            .with_min_inner_size([950., 600.])
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../icon.png")).unwrap())
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "SenaClips",
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_theme(eg::Theme::Dark);
            cc.egui_ctx.set_visuals(eg::Visuals::dark());
            cc.egui_ctx.style_mut(|s| {
                s.spacing.item_spacing = eg::vec2(9., 9.);
                s.spacing.button_padding = eg::vec2(10., 6.);
                s.visuals.panel_fill = Color32::from_rgb(20, 24, 29);
                s.visuals.selection.bg_fill = Color32::from_rgb(57, 85, 65);
                s.visuals.widgets.active.fg_stroke.color = LIME;
            });
            Ok(Box::new(a))
        }),
    )
}
