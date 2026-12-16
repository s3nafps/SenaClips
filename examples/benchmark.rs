// cargo run --release --example benchmark -- FILE.mp4 15.2,41.6,58.1
use senaclips::*;
fn main() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    anyhow::ensure!(
        args.len() == 3,
        "Provide a recording and comma-separated event times in seconds"
    );
    let mut labels = args[2]
        .split(',')
        .map(str::parse::<f64>)
        .collect::<Result<Vec<_>, _>>()?;
    let total = labels.len();
    let start = std::time::Instant::now();
    let job = Job::default();
    let p = Project {
        files: vec![args[1].clone().into()],
        count: total.clamp(6, 50),
        ..Default::default()
    };
    let duration = probe(&job, &p.files[0])?.0;
    let clips = detect::analyze(&job, &p)?;
    let mut errors = vec![];
    let mut false_positives = vec![];
    for c in &clips {
        let nearest = labels
            .iter()
            .enumerate()
            .map(|(i, t)| (i, (t - c.peak).abs()))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, dt)) = nearest.filter(|v| v.1 <= 3.) {
            labels.remove(i);
            errors.push(dt)
        } else {
            false_positives.push(c.peak)
        }
    }
    let matches = errors.len() as f64;
    println!("Precision {:.3}, recall {:.3}, false positives {:?}, missed {:?}, absolute errors (s) {:?}, speed {:.2}x",matches/clips.len().max(1) as f64,matches/total as f64,false_positives,labels,errors,duration/start.elapsed().as_secs_f64());
    Ok(())
}
