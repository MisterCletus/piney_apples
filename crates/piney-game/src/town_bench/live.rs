//! Optional window measurements for the Deck. No fences, per-frame I/O,
//! screen contents, pad input or player data. Flush after a minute or on exit.
use std::fs::File;
use std::io::{BufWriter, Write};
use std::time::{Duration, Instant};

pub(crate) struct Trace {
    file: File,
    rows: Vec<Row>,
    origin: Option<Instant>,
    begin: Instant,
    ticked: Instant,
    acquired: Option<Instant>,
    before: u64,
}

struct Row {
    at: Duration,
    steps: u64,
    tick: Duration,
    surface: Option<Duration>,
    present: Option<Duration>,
    total: Duration,
    output: crate::deck::Output,
    missed: u32,
}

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
        Self { file, rows: Vec::with_capacity(MAX), origin: None, begin: now, ticked: now, acquired: None, before: 0 }
    }

    pub(crate) fn start(&mut self, frame: u64) {
        self.begin = Instant::now();
        self.origin.get_or_insert(self.begin);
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
            present: self.acquired.map(|s| end - s),
            total: end - self.begin,
            output,
            missed,
        });
        self.rows.len() >= MAX || at >= Duration::from_secs(60)
    }
}

impl Drop for Trace {
    fn drop(&mut self) {
        let mut out = BufWriter::new(&self.file);
        if let Err(e) = write(&mut out, &self.rows).and_then(|()| out.flush()) {
            tracing::warn!("could not save redraw timings: {e}");
        }
    }
}

fn write(out: &mut impl Write, rows: &[Row]) -> std::io::Result<()> {
    writeln!(
        out,
        "start_us,interval_us,outside_redraw_us,game_steps,tick_draw_us,acquire_us,present_us,total_us,pose,models_interpolated,missed_slots"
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
        writeln!(out, "{},{},{},{}", r.total.as_micros(), pose, n, r.missed)?;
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
                steps: 1,
                tick: d(4000),
                surface: Some(d(300)),
                present: Some(d(40)),
                total: d(4340),
                output: crate::deck::Output::Intermediate(4),
                missed: 0,
            },
            Row {
                at: d(16680),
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
        assert!(csv.ends_with("0,,,1,4000,300,40,4340,intermediate,4,0\n16680,16680,12340,0,3,,,9,repeat,0,2\n"));
    }
}
