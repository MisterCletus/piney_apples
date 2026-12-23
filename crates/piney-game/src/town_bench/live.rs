//! Optional window measurements for the Deck. No fences, per-frame I/O,
//! screen contents, pad input or player data. Resolve after three minutes or on exit.
use std::fs::File;
use std::io::{BufWriter, Write};
use std::time::{Duration, Instant};

mod draw_timer;

pub(crate) struct Trace {
    timer: Option<draw_timer::Timings>,
    wait: Duration,
    ready: Option<Duration>,
    models: Option<(usize, usize)>,
    #[cfg(target_os = "linux")]
    load: Option<load::Sampler>,
    file: File,
    rows: Vec<Row>,
    origin: Option<Instant>,
    begin: Instant,
    ticked: Instant,
    acquired: Option<Instant>,
    before: u64,
}

struct Row {
    wait: Duration,
    ready: Option<Duration>,
    models: Option<(usize, usize)>,
    gpu_us: Option<u64>,
    at: Duration,
    steps: u64,
    tick: Duration,
    surface: Option<Duration>,
    present: Option<Duration>,
    total: Duration,
    output: crate::deck::Output,
    missed: u32,
}

#[cfg(target_os = "linux")]
mod load;

const MAX: usize = 30_000;

impl Trace {
    pub(crate) fn requested() -> Option<Self> {
        let path = std::env::var_os("PINEY_REDRAW_CSV")?;
        match File::create_new(path) {
            Ok(file) => Some(Self::new(file)),
            Err(e) => {
                tracing::warn!("could not start redraw timings: {e}");
                None
            }
        }
    }

    fn new(file: File) -> Self {
        let now = Instant::now();
        Self {
            #[cfg(target_os = "linux")]
            load: load::Sampler::requested(),
            file,
            timer: None,
            wait: Duration::ZERO,
            ready: None,
            models: None,
            rows: Vec::with_capacity(MAX),
            origin: None,
            begin: now,
            ticked: now,
            acquired: None,
            before: 0,
        }
    }

    pub(crate) fn set_device(&mut self, gpu: &piney_render::Gpu) {
        self.timer = draw_timer::Timings::new(gpu);
    }

    pub(crate) fn mark_draw(&mut self, renderer: &mut dyn piney_render::Renderer, frame: &piney_render::Frame) {
        let mut count = 0;
        let mut with_nodes = 0;
        for c in &frame.cmds {
            if let piney_render::Cmd::Model(m) = c {
                count += 1;
                with_nodes += usize::from(!m.nodes.is_empty());
            }
        }
        self.models = Some((count, with_nodes));
        if let Some(timer) = &mut self.timer {
            timer.mark(renderer, self.rows.len());
        }
    }

    pub(crate) fn handoff(&mut self, ready: Instant, waited: bool) {
        self.ready = Some(ready - self.begin);
        if waited {
            self.wait = ready.elapsed();
        }
    }

    pub(crate) fn start(&mut self, frame: u64) {
        self.models = None;
        self.wait = Duration::ZERO;
        self.ready = None;
        self.begin = Instant::now();
        self.origin.get_or_insert(self.begin);
        #[cfg(target_os = "linux")]
        if let Some(load) = &mut self.load {
            load.sample(self.begin);
        }
        self.before = frame;
        self.acquired = None;
    }

    pub(crate) fn ticked(&mut self) {
        self.ticked = Instant::now();
    }

    pub(crate) fn acquired(&mut self) {
        self.acquired = Some(Instant::now());
    }

    /// True at the recording limit. Dropping this trace then writes once.
    pub(crate) fn end(&mut self, end: Instant, frame: u64, output: crate::deck::Output, missed: u32) -> bool {
        let at = self.begin - self.origin.unwrap_or(self.begin);
        self.rows.push(Row {
            at,
            steps: frame.saturating_sub(self.before),
            tick: self.ticked - self.begin,
            surface: self.acquired.map(|s| s - self.ticked),
            present: self.acquired.map(|s| (end - s).saturating_sub(self.wait)),
            wait: self.wait,
            ready: self.ready,
            models: self.models,
            gpu_us: None,
            total: end - self.begin,
            output,
            missed,
        });
        self.rows.len() >= MAX || at >= Duration::from_secs(180)
    }
}

impl Drop for Trace {
    fn drop(&mut self) {
        if let Some(t) = self.timer.take() {
            t.resolve(&mut self.rows);
        }
        let mut out = BufWriter::new(&self.file);
        if let Err(e) = write(&mut out, &self.rows).and_then(|()| out.flush()) {
            tracing::warn!("could not save redraw timings: {e}");
        }
    }
}

fn write(out: &mut impl Write, rows: &[Row]) -> std::io::Result<()> {
    writeln!(
        out,
        "start_us,interval_us,outside_redraw_us,game_steps,tick_draw_us,acquire_us,present_us,total_us,pose,models_interpolated,missed_slots,rigid_matches,handoff_wait_us,ready_us,finish_interval_us,canvas_gpu_us,model_draws,draws_with_nodes,snow_interpolated"
    )?;
    let mut previous: Option<&Row> = None;
    for r in rows {
        write!(out, "{},", r.at.as_micros())?;
        if let Some(p) = previous {
            let dt = r.at - p.at;
            write!(out, "{},{},", dt.as_micros(), dt.saturating_sub(p.total).as_micros())?;
        } else {
            write!(out, ",,")?;
        }
        write!(out, "{},{},", r.steps, r.tick.as_micros())?;
        if let (Some(s), Some(p)) = (r.surface, r.present) {
            write!(out, "{},{},", s.as_micros(), p.as_micros())?;
        } else {
            write!(out, ",,")?;
        }
        let (pose, n) = r.output.fields();
        let (rigid, flakes) = match r.output {
            crate::deck::Output::Intermediate(_, rigid, flakes) => (rigid, flakes),
            _ => (0, 0),
        };
        write!(out, "{},{},{},{},{},{},", r.total.as_micros(), pose, n, r.missed, rigid, r.wait.as_micros())?;
        if let Some(ready) = r.ready {
            write!(out, "{}", ready.as_micros())?;
        }
        write!(out, ",")?;
        if let Some(p) = previous
            && r.surface.is_some()
            && p.surface.is_some()
        {
            write!(out, "{}", (r.at + r.total).saturating_sub(p.at + p.total).as_micros())?;
        }
        write!(out, ",")?;
        if let Some(g) = r.gpu_us {
            write!(out, "{g}")?;
        }
        if let Some((models, nodes)) = r.models {
            writeln!(out, ",{models},{nodes},{flakes}")?;
        } else {
            writeln!(out, ",,,{flakes}")?;
        }
        previous = Some(r);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_repeat_from_no_surface() {
        let d = Duration::from_micros;
        let rows = [
            Row {
                at: d(0),
                wait: d(0),
                ready: Some(d(4320)),
                models: Some((8, 3)),
                gpu_us: Some(1324),
                steps: 1,
                tick: d(4000),
                surface: Some(d(300)),
                present: Some(d(40)),
                total: d(4340),
                output: crate::deck::Output::Intermediate(4, 2, 7),
                missed: 0,
            },
            Row {
                at: d(16680),
                wait: d(0),
                ready: None,
                models: None,
                gpu_us: None,
                steps: 0,
                tick: d(3),
                surface: None,
                present: None,
                total: d(9),
                output: crate::deck::Output::Repeat,
                missed: 2,
            },
        ];
        let mut csv = Vec::new();
        write(&mut csv, &rows).unwrap();
        let csv = String::from_utf8(csv).unwrap();
        assert!(csv.ends_with("0,,,1,4000,300,40,4340,intermediate,4,0,2,0,4320,,1324,8,3,7\n16680,16680,12340,0,3,,,9,repeat,0,2,0,0,,,,,,0\n"));
    }
}
