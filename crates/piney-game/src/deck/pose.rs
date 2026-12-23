//! A render-only sample between two consecutive, eligible field frames.
//! There is no image blending and no extra simulation or audio tick.
use piney_render::{Cmd, Frame, Mat4, ModelDraw};

/// Projection, placement and each skinned node are already composed into
/// homogeneous matrices. Interpolate before perspective division. Refuse
/// non-finite inputs, large rotations and singular midpoints (lit geometry
/// needs the inverse). Negative scales are fine if the handedness agrees.
fn between(a: &Mat4, b: &Mat4) -> Option<Mat4> {
    let a = glam::Mat4::from_cols_array_2d(a);
    let b = glam::Mat4::from_cols_array_2d(b);
    if !a.is_finite() || !b.is_finite() {
        return None;
    }
    if a == b {
        return Some(a.to_cols_array_2d());
    }
    let m = a * 0.5 + b * 0.5;
    let (da, db, dm) = (a.determinant(), b.determinant(), m.determinant());
    if ![da, db, dm].iter().all(|d| d.is_finite() && *d != 0.0)
        || da.signum() != db.signum()
        || da.signum() != dm.signum()
        || dm.abs() < 0.60 * da.abs().max(db.abs())
    {
        return None;
    }
    Some(m.to_cols_array_2d())
}

fn compatible(a: &ModelDraw, b: &ModelDraw) -> bool {
    a.file == b.file
        && a.model == b.model
        && a.finer == b.finer
        && a.nodes.len() == b.nodes.len()
        && a.mmats.iter().map(|m| m.index).eq(b.mmats.iter().map(|m| m.index))
        && a.state.scissor == b.state.scissor
        && a.state.blend == b.state.blend
        && a.reject_outside == b.reject_outside
        && a.div_z == b.div_z
}

/// A model can occur more than once. A changing draw-list index alone
/// does not identify it. Compare projected origins for repeated meshes
/// and reject jumps over a quarter screen or across the eye plane.
fn distance(a: &Mat4, b: &Mat4) -> Option<f32> {
    let (p, q) = (a[3], b[3]);
    if p == q {
        return Some(0.0);
    }
    let depth = p[3].abs().max(q[3].abs());
    if depth < 0.001 || (p[3] - q[3]).abs() > depth * 0.45 {
        return None;
    }
    let x = p[0] / p[3] - q[0] / q[3];
    let y = p[1] / p[3] - q[1] / q[3];
    let z = (p[3] - q[3]) / depth * 128.0;
    let d = x * x + y * y + z * z;
    (d <= 128.0 * 128.0).then_some(d)
}

/// Match in both directions. If two identical instances tie, leave them
/// alone instead of moving a character into its neighbour's position.
fn nearest<'a>(target: &ModelDraw, frame: &'a Frame) -> Option<(usize, &'a ModelDraw)> {
    let mut best = f32::INFINITY;
    let mut result = None;
    for (idx, cmd) in frame.cmds.iter().enumerate() {
        let Cmd::Model(m) = cmd else { continue };
        if !compatible(m, target) {
            continue;
        }
        let Some(d) = distance(&target.to_screen, &m.to_screen) else { continue };
        if d < best {
            result = Some((idx, m.as_ref()));
            best = d;
        } else if d == best {
            result = None;
        }
    }
    result
}

pub(super) fn midpoint(old: &Frame, new: &Frame) -> Option<(Frame, usize)> {
    if old.field_mode
        || new.field_mode
        || (old.width, old.height) != (new.width, new.height)
        || old.reads_previous()
        || new.reads_previous()
    {
        return None;
    }
    let mut mid = new.clone();
    let mut changed = 0;
    let mut total = 0;
    let mut matched = 0;
    for (idx, cmd) in mid.cmds.iter_mut().enumerate() {
        let Cmd::Model(m) = cmd else { continue };
        total += 1;
        let Some((_, last)) = nearest(m, old) else { continue };
        if nearest(last, new).is_none_or(|(i, _)| i != idx) {
            continue;
        }
        if m.to_screen == last.to_screen && m.nodes == last.nodes {
            matched += 1;
            continue;
        }
        let Some(screen) = between(&last.to_screen, &m.to_screen) else { continue };
        let Some(nodes) = last.nodes.iter().zip(&m.nodes).map(|(a, b)| between(a, b)).collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        m.to_screen = screen;
        m.nodes = nodes;
        matched += 1;
        changed += 1;
    }
    // Most of a changed shot has no correspondence. HUD primitives,
    // particles, shadow packets and all texture commands keep their tick.
    (changed > 0 && matched * 2 >= total).then_some((mid, changed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use piney_render::{Blend, DrawState, Filter, TexFunc, TexParams};
    fn tx(x: f32) -> Mat4 {
        glam::Mat4::from_translation(glam::Vec3::new(x, 0.0, 0.0)).to_cols_array_2d()
    }
    fn draw(id: u32, x: f32) -> Cmd {
        Cmd::Model(Box::new(ModelDraw {
            file: "fixture".into(),
            model: id,
            to_screen: tx(x),
            nodes: vec![tx(x + 4.0)],
            mmats: vec![],
            state: DrawState::sprite(Blend::MIX, None),
            tex: TexParams { func: TexFunc::Modulate, use_alpha: true, filter: Filter::Linear },
            clut_swaps: vec![],
            tex_swaps: vec![],
            fog: None,
            depth_fog: None,
            lights: None,
            morph: vec![],
            reject_outside: false,
            div_z: 1000.0,
            edits: None,
            finer: Some(42),
        }))
    }
    fn scene(cmds: Vec<Cmd>) -> Frame {
        Frame { cmds, ..Frame::new() }
    }
    #[test]
    fn projection_and_bones_move_halfway_without_mutating_either_game_frame() {
        let a = scene(vec![draw(1, 10.0)]);
        let b = scene(vec![draw(1, 18.0)]);
        let (out, n) = midpoint(&a, &b).unwrap();
        assert_eq!(n, 1);
        assert_eq!(out, scene(vec![draw(1, 14.0)]));
        assert_eq!(a, scene(vec![draw(1, 10.0)]));
        assert_eq!(b, scene(vec![draw(1, 18.0)]));
    }
    #[test]
    fn draw_order_is_not_identity() {
        let a = scene(vec![draw(1, 30.0), draw(1, 100.0)]);
        let b = scene(vec![draw(1, 90.0), draw(1, 42.0)]);
        assert_eq!(midpoint(&a, &b).unwrap().0, scene(vec![draw(1, 95.0), draw(1, 36.0)]));
    }
    #[test]
    fn cuts_ambiguous_models_and_movies_fall_back() {
        let a = scene(vec![draw(1, 0.0)]);
        for b in [
            a.clone(),
            scene(vec![draw(2, 10.0)]),
            scene(vec![draw(1, 200.0)]),
            scene(vec![draw(1, 2.0), draw(1, -2.0)]),
            Frame { field_mode: true, ..scene(vec![draw(1, 2.0)]) },
        ] {
            assert!(midpoint(&a, &b).is_none());
        }
        let mut bad = tx(2.0);
        bad[0][0] = f32::NAN;
        assert!(between(&tx(1.0), &bad).is_none());
        let turn = glam::Mat4::from_rotation_y(std::f32::consts::PI).to_cols_array_2d();
        assert!(between(&tx(0.0), &turn).is_none());
    }
    #[test]
    fn original_detail_only_changes_the_model_hint() {
        let mut a = scene(vec![draw(2, 0.0)]);
        let mut expected = a.clone();
        let Cmd::Model(m) = &mut expected.cmds[0] else { unreachable!() };
        m.finer = None;
        super::super::Clock { original_detail: true, ..Default::default() }.detail(&mut a);
        assert_eq!(a, expected);
    }

    #[test]
    fn queued_game_frames_survive_extra_poses_and_scene_cuts() {
        use crate::deck::History;
        use crate::extra::catch_up::CatchUp;
        let mut h = History::default();
        let mut queue = CatchUp::default();
        let key = Some([0; 6]);
        let mut poses = Vec::new();
        for tick in 0..30 {
            let source = scene(vec![draw(1, tick as f32 * 2.0)]);
            queue.stepped(source.clone(), None, |_, _| unreachable!());
            if let Some((mid, count)) = h.advance(key, true, queue.pair()) {
                assert_eq!(count, 1);
                assert_eq!(mid, scene(vec![draw(1, tick as f32 * 2.0 - 1.0)]));
                poses.push(mid);
            }
            assert_eq!(queue.latest(), Some(&source));
            assert!(queue.pending());
            queue.draw(|f, _| poses.push(f.clone()));
            assert!(!queue.pending());
            assert_eq!(queue.latest(), Some(&source));
        }
        assert_eq!(poses.len(), 59);
        for (i, pose) in poses.iter().enumerate() {
            assert_eq!(*pose, scene(vec![draw(1, i as f32)]));
        }
        queue.stepped(scene(vec![draw(1, 62.0)]), None, |_, _| unreachable!());
        assert!(h.advance(Some([1; 6]), true, queue.pair()).is_none());
        assert!(h.advance(Some([1; 6]), false, queue.pair()).is_none());
        assert!(h.advance(None, true, queue.pair()).is_none());
    }
    #[test]
    fn fast_forward_is_opt_in_by_keyboard_in_the_trial_profile() {
        let profile = crate::settings::Settings::read("rewind = false\nfast_forward_button = \"none\"\n");
        let cfg = crate::extra::fast::Config::of(&profile);
        assert!(cfg.button.is_none());
    }
}
