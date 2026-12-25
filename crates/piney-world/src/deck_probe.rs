//! Per-step observations on the game thread. No state enters a save or a replay.
use std::cell::Cell;
#[derive(Default, Clone, Copy)]
pub struct Probe {
    pub camera: u32,
    pub line: bool,
    pub sphere: bool,
    pub offset: f32,
    pub radius: f32,
    pub lights: usize,
    pub draws: u32,
    pub holds: u32,
    pub pattern: Option<u16>,
    pub alpha: Option<i32>,
}
thread_local! {
    static STEP: Cell<Option<Probe>> = const {Cell::new(None)};
}
pub fn begin() {
    STEP.set(Some(Probe::default()));
}
pub fn end() -> Probe {
    STEP.take().unwrap_or_default()
}
pub(crate) fn observe(f: impl FnOnce(&mut Probe)) {
    if let Some(mut p) = STEP.get() {
        f(&mut p);
        STEP.set(Some(p));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_probe_is_opt_in_and_fresh() {
        observe(|p| p.line = true);
        begin();
        observe(|p| p.holds += 1);
        observe(|p| p.pattern = Some(0));
        let p = end();
        assert!(!p.line && p.holds == 1 && p.pattern == Some(0));
        assert!(end().pattern.is_none());
    }
}
