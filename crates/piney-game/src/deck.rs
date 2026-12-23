//! Optional Deck presentation cadence. The simulation retains its own clock.
//! A target is measured from the previous slot, never from the end of a draw.
mod pose;

use piney_render::Frame;
use std::time::{Duration, Instant};

pub(crate) type Scene = [i32; 6];

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) enum Output {
    #[default]
    Repeat,
    Original,
    Intermediate(usize),
    Other,
}

impl Output {
    pub fn fields(self) -> (&'static str, usize) {
        match self {
            Self::Repeat => ("repeat", 0),
            Self::Original => ("original", 0),
            Self::Intermediate(n) => ("intermediate", n),
            Self::Other => ("other", 0),
        }
    }
}

#[derive(Default)]
pub(crate) struct History(Option<Scene>);

impl History {
    /// Only successive single, unbroken simulation ticks may be joined.
    /// When there was a missed presentation slot, use the latest state.
    pub fn advance(
        &mut self,
        scene: Option<Scene>,
        continuous: bool,
        pair: Option<(&Frame, &Frame)>,
    ) -> Option<(Frame, usize)> {
        let previous = std::mem::replace(&mut self.0, scene);
        if !continuous || scene.is_none() || previous != scene {
            return None;
        }
        let (old, new) = pair?;
        pose::midpoint(old, new)
    }
}

// One 59.94 Hz vertical blank rounded up to a nanosecond. Using the same
// period for both rates prevents a 30 -> 60 change from shifting phase.
pub(crate) const SLOT: Duration = Duration::from_nanos(16_683_351);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rate {
    Native,
    Smooth,
}

#[derive(Default)]
pub(crate) struct Clock {
    pub rate: Option<Rate>,
    pub original_detail: bool,
    pub next: Option<Instant>,
    pub missed: u32,
    pub history: History,
    pub output: Output,
    stride: u32,
}

impl Clock {
    /// Skip obsolete presentation slots on a stall. The existing game
    /// scheduler receives the elapsed slot time, including skipped slots.
    pub fn start(&mut self, now: Instant) -> Option<Instant> {
        self.missed = 0;
        let Some(next) = self.next else { return Some(now) };
        let late = now.checked_duration_since(next)?;
        if late >= Duration::from_secs(1) {
            self.missed = (late.as_secs_f64() / (SLOT * self.stride).as_secs_f64()) as u32;
            return Some(now);
        }
        let period = SLOT * self.stride;
        self.missed = (late.as_nanos() / period.as_nanos()) as u32;
        Some(next + period * self.missed)
    }

    pub fn schedule(&mut self, slot: Instant, blanks: u32, fast: bool) {
        if let Some(rate) = self.rate {
            self.stride = if rate == Rate::Native && !fast && blanks == 2 { 2 } else { 1 };
            self.next = Some(slot + SLOT * self.stride);
        }
    }

    pub fn detail(&self, frame: &mut piney_render::Frame) {
        if self.original_detail {
            for cmd in &mut frame.cmds {
                if let piney_render::Cmd::Model(m) = cmd {
                    m.finer = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extra::fast::{Due, Pace};

    #[test]
    fn both_clocks_keep_real_time_with_render_cost_and_wake_jitter() {
        for rate in [Rate::Native, Rate::Smooth] {
            let mut clock = Clock { rate: Some(rate), ..Default::default() };
            let mut game = Pace::default();
            let first = Instant::now();
            let mut last = first;
            let mut advances = 0;
            for i in 0..=if rate == Rate::Smooth { 3600 } else { 1800 } {
                let wake = clock.next.unwrap_or(first) + Duration::from_micros((i * 127) % 1500);
                let at = clock.start(wake).unwrap();
                let Due::Ticks(n) = game.due(at - last, 2.0, None, at) else { unreachable!() };
                assert!(n <= 1);
                advances += n;
                clock.schedule(at, 2, false);
                assert_eq!(clock.start(wake + Duration::from_millis(12)), None);
                last = at;
            }
            assert_eq!(advances, 1800);
            assert_eq!(last - first, SLOT * 3600);
        }
    }

    #[test]
    fn stall_drops_old_slots_and_menu_is_full_rate() {
        let mut c = Clock { rate: Some(Rate::Native), ..Default::default() };
        let start = Instant::now();
        c.schedule(start, 2, false);
        assert_eq!(c.next, Some(start + SLOT * 2));
        let slot = c.start(start + SLOT * 7).unwrap();
        assert_eq!(slot, start + SLOT * 6);
        assert_eq!(c.missed, 2);
        c.schedule(slot, 1, false);
        assert_eq!(c.next, Some(slot + SLOT));
        c.schedule(slot, 2, true);
        assert_eq!(c.next, Some(slot + SLOT));
        let wake = slot + Duration::from_secs(4);
        assert_eq!(c.start(wake), Some(wake));
        assert!(c.missed > 0);
    }

    #[test]
    fn no_option_leaves_redraws_to_the_original_window() {
        let mut c = Clock::default();
        let t = Instant::now();
        c.schedule(t, 2, false);
        assert_eq!(c.next, None);
        assert_eq!(c.start(t), Some(t));
    }
}
