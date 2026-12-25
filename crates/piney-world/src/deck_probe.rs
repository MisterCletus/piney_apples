//! Per-step observations on the game thread. No state enters a save or a replay.
use std::cell::Cell;
#[derive(Default, Clone, Copy)]
pub struct Probe {
    pub player_steps: u32,
    pub player_dust: u32,
    pub other_dust: u32,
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
/// Record a running footstep effect request after the effect system ran.
/// A successful allocation may still be outside the camera view.
pub fn dust(player: bool, made: bool) {
    observe(|p| {
        if player {
            p.player_steps += 1;
            p.player_dust += u32::from(made);
        } else {
            p.other_dust += u32::from(made);
        }
    });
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
        dust(true, false);
        dust(true, true);
        dust(false, true);
        let p = end();
        assert_eq!((p.player_steps, p.player_dust, p.other_dust), (2, 1, 1));
        assert!(!p.line && p.holds == 1 && p.pattern == Some(0));
        assert!(end().pattern.is_none());
    }
}
