//! Rigid joints and poses: what makes a mecha move.
//!
//! No skinning. A mecha is an assembly of rigid parts, so the whole animation system
//! needs is a parent-child hierarchy, a joint per part, and a curve that drives each
//! joint. That is a much smaller problem than a character rig, and treating it as the
//! smaller problem is the point.
//!
//! Everything here is a pure function of time. Given the same `t`, the rig produces the
//! same pose, always - the renderer's determinism guarantee would be worthless if the
//! animation it renders was not deterministic too.

use crate::math::Vec3;

/// A rigid pose: rotation then translation. `apply(p) = rot * p + trans`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub rot: [[f64; 3]; 3],
    pub trans: Vec3,
}

impl Default for Pose {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Pose {
    pub const IDENTITY: Pose = Pose {
        rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        trans: Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    };

    /// `self ∘ other`: apply `other` first, then `self`. Parent-child composition uses
    /// this order, so a child's local pose is expressed in its parent's frame.
    #[must_use]
    pub fn then(&self, other: &Pose) -> Pose {
        let r = mul3(&self.rot, &other.rot);
        Pose {
            rot: r,
            trans: self.trans + mul3v(&self.rot, other.trans),
        }
    }

    #[must_use]
    pub fn apply(&self, p: Vec3) -> Vec3 {
        mul3v(&self.rot, p) + self.trans
    }

    /// Rotation of `radians` about `axis` (normalised) passing through `pivot`, as a
    /// pose. Rotating about a point rather than the origin is what a joint is: the
    /// shoulder turns the arm about the shoulder, not about the world origin.
    #[must_use]
    pub fn rotation_about(axis: Vec3, radians: f64, pivot: Vec3) -> Pose {
        let r = axis_angle(&axis.normalized(), radians);
        Pose {
            rot: r,
            trans: pivot - mul3v(&r, pivot),
        }
    }

    #[must_use]
    pub fn translation(delta: Vec3) -> Pose {
        Pose {
            rot: Pose::IDENTITY.rot,
            trans: delta,
        }
    }
}

/// What kind of motion a joint allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JointKind {
    /// Rotation about an axis through the pivot; value is an angle in radians.
    Revolute,
    /// Translation along an axis; value is a distance in metres.
    Prismatic,
}

/// One joint in the hierarchy.
#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    /// Matches the name of the part this joint drives.
    pub name: String,
    /// Parent joint, or `None` for a root. Index into `Rig::joints`.
    pub parent: Option<usize>,
    /// Point the joint turns about, in the parent's frame.
    pub pivot: Vec3,
    /// Rotation or travel axis in the parent's frame.
    pub axis: Vec3,
    pub kind: JointKind,
    /// Hard stops, in radians or metres. A mecha's elbow does not bend backwards, and
    /// a driven curve that asks for it should be stopped rather than trusted.
    pub limits: Option<(f64, f64)>,
}

impl Joint {
    #[must_use]
    pub fn revolute(name: impl Into<String>, axis: Vec3, pivot: Vec3) -> Self {
        Self {
            name: name.into(),
            parent: None,
            pivot,
            axis,
            kind: JointKind::Revolute,
            limits: None,
        }
    }

    #[must_use]
    pub fn prismatic(name: impl Into<String>, axis: Vec3) -> Self {
        Self {
            name: name.into(),
            parent: None,
            pivot: Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            axis,
            kind: JointKind::Prismatic,
            limits: None,
        }
    }

    #[must_use]
    pub fn child_of(mut self, parent: usize) -> Self {
        self.parent = Some(parent);
        self
    }

    #[must_use]
    pub fn limited(mut self, lo: f64, hi: f64) -> Self {
        let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
        self.limits = Some((lo, hi));
        self
    }

    /// Pose of this joint relative to its parent, at a given joint value.
    #[must_use]
    pub fn local(&self, value: f64) -> Pose {
        match self.kind {
            JointKind::Revolute => Pose::rotation_about(self.axis, value, self.pivot),
            JointKind::Prismatic => Pose::translation(self.axis.normalized() * value),
        }
    }

    fn clamp(&self, value: f64) -> f64 {
        match self.limits {
            Some((lo, hi)) => value.clamp(lo, hi),
            None => value,
        }
    }
}

/// How a channel moves between two keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Easing {
    /// Constant speed. Mechanical, and right for a servo that does not ramp.
    Linear,
    /// Ease in and out, so the motion has weight. What a heavy limb actually does.
    Smooth,
}

impl Easing {
    fn blend(self, u: f64) -> f64 {
        match self {
            Easing::Linear => u,
            Easing::Smooth => u * u * (3.0 - 2.0 * u),
        }
    }
}

/// Keyframed driver for one joint.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub joint: usize,
    /// `(time in seconds, joint value)`, sorted by time.
    pub keys: Vec<(f64, f64)>,
    pub easing: Easing,
}

impl Channel {
    /// Value at `t`, clamped to the first and last keys. Before the first key and after
    /// the last, the joint holds still rather than extrapolating into nonsense.
    #[must_use]
    pub fn sample(&self, t: f64) -> f64 {
        match self.keys.len() {
            0 => 0.0,
            1 => self.keys[0].1,
            _ => {
                if t <= self.keys[0].0 {
                    return self.keys[0].1;
                }
                let last = self.keys[self.keys.len() - 1];
                if t >= last.0 {
                    return last.1;
                }
                // Small key counts are the normal case here, so a scan is faster than
                // building an index and keeps the code obviously correct.
                for w in self.keys.windows(2) {
                    let (t0, v0) = w[0];
                    let (t1, v1) = w[1];
                    if t >= t0 && t <= t1 {
                        let span = t1 - t0;
                        if span <= 1e-12 {
                            return v1;
                        }
                        let u = self.easing.blend((t - t0) / span);
                        return v0 + (v1 - v0) * u;
                    }
                }
                last.1
            }
        }
    }
}

/// A whole articulated assembly: joints plus the curves that drive them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rig {
    pub joints: Vec<Joint>,
    pub channels: Vec<Channel>,
}

impl Rig {
    #[must_use]
    pub fn new(joints: Vec<Joint>) -> Self {
        Self {
            joints,
            channels: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_channel(mut self, channel: Channel) -> Self {
        self.channels.push(channel);
        self
    }

    /// Joint values at `t`, after limits. One entry per joint, in joint order.
    #[must_use]
    pub fn values(&self, t: f64) -> Vec<f64> {
        let mut out: Vec<f64> = self
            .joints
            .iter()
            .map(|j| j.clamp(0.0))
            .collect();
        for channel in &self.channels {
            if channel.joint < out.len() {
                let raw = channel.sample(t);
                out[channel.joint] = self.joints[channel.joint].clamp(raw);
            }
        }
        out
    }

    /// World pose of every joint at `t`. A child's pose includes its parent's, which is
    /// what makes rotating a shoulder swing everything below it.
    #[must_use]
    pub fn poses(&self, t: f64) -> Vec<Pose> {
        self.poses_from(&self.values(t))
    }

    /// Same, from values the caller already sampled - so a pose can be checked against
    /// hand-computed angles without going through the curves.
    #[must_use]
    pub fn poses_from(&self, values: &[f64]) -> Vec<Pose> {
        let mut out: Vec<Pose> = vec![Pose::IDENTITY; self.joints.len()];
        // Joints are expected in parent-first order; a malformed rig would otherwise
        // recurse forever, so a joint whose parent is not yet resolved simply gets the
        // identity and the caller sees an obviously wrong pose rather than a hang.
        let mut resolved = vec![false; self.joints.len()];
        for _ in 0..self.joints.len() {
            let mut progress = false;
            for (i, joint) in self.joints.iter().enumerate() {
                if resolved[i] {
                    continue;
                }
                // Limits are a property of the joint, so they apply here too - this is
                // the path a caller uses to check a hand-computed angle, and a stop that
                // only worked on the curve path would be a trap.
                let value = joint.clamp(values.get(i).copied().unwrap_or(0.0));
                let local = joint.local(value);
                match joint.parent {
                    None => {
                        out[i] = local;
                        resolved[i] = true;
                        progress = true;
                    }
                    Some(p) if p < i && resolved[p] => {
                        out[i] = out[p].then(&local);
                        resolved[i] = true;
                        progress = true;
                    }
                    Some(_) => {}
                }
            }
            if !progress {
                break;
            }
        }
        out
    }

    /// Last keyframe time across every channel: the length of the animation.
    #[must_use]
    pub fn duration(&self) -> f64 {
        self.channels
            .iter()
            .filter_map(|c| c.keys.last().map(|k| k.0))
            .fold(0.0, f64::max)
    }
}

fn mul3(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0f64; 3]; 3];
    for (r, row) in out.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    out
}

fn mul3v(m: &[[f64; 3]; 3], v: Vec3) -> Vec3 {
    Vec3 {
        x: m[0][0] * v.x + m[0][1] * v.y + m[0][2] * v.z,
        y: m[1][0] * v.x + m[1][1] * v.y + m[1][2] * v.z,
        z: m[2][0] * v.x + m[2][1] * v.y + m[2][2] * v.z,
    }
}

/// Rodrigues rotation.
fn axis_angle(axis: &Vec3, radians: f64) -> [[f64; 3]; 3] {
    let (x, y, z) = (axis.x, axis.y, axis.z);
    let (s, c) = radians.sin_cos();
    let t = 1.0 - c;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f64, y: f64, z: f64) -> Vec3 {
        Vec3 { x, y, z }
    }

    fn close(a: Vec3, b: Vec3, eps: f64) -> bool {
        (a - b).len() < eps
    }

    #[test]
    fn a_quarter_turn_about_a_pivot_lands_where_it_should() {
        // The shoulder analogy: a point 1 m out along +X, turned 90 degrees about the Z
        // axis through the origin, has to come out 1 m along +Y. Sign checked against
        // the right-hand rule, which is where a joint flip usually hides.
        let pose = Pose::rotation_about(v(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_2, v(0.0, 0.0, 0.0));
        let out = pose.apply(v(1.0, 0.0, 0.0));
        assert!(close(out, v(0.0, 1.0, 0.0), 1e-12), "got {out:?}");

        // Now with the pivot offset: a point at the pivot must not move at all.
        let pivot = v(2.0, 3.0, 0.0);
        let pose = Pose::rotation_about(v(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_2, pivot);
        assert!(
            close(pose.apply(pivot), pivot, 1e-12),
            "the pivot itself must stay put"
        );
        // And a point one metre out from the pivot swings around it.
        let out = pose.apply(pivot + v(1.0, 0.0, 0.0));
        assert!(close(out, pivot + v(0.0, 1.0, 0.0), 1e-12), "got {out:?}");
    }

    #[test]
    fn a_child_joint_inherits_its_parents_turn() {
        // Root at the origin, child pivoted 2 m out along +X. Turning the root 90 degrees
        // must carry the child to (0, 2, 0) - if it does not, the hierarchy is being
        // applied in the wrong order and every limb will point the wrong way.
        let rig = Rig::new(vec![
            Joint::revolute("shoulder", v(0.0, 0.0, 1.0), v(0.0, 0.0, 0.0)),
            Joint::revolute("elbow", v(0.0, 0.0, 1.0), v(2.0, 0.0, 0.0)).child_of(0),
        ]);
        let quarter = std::f64::consts::FRAC_PI_2;
        // A joint's frame is its parent's frame turned about the pivot, so the frame's
        // own translation stays at zero here. What has to swing is the point of
        // attachment: the child pivot, 2 m along +X in the parent's frame.
        let poses = rig.poses_from(&[quarter, 0.0]);
        assert!(
            close(poses[1].apply(v(2.0, 0.0, 0.0)), v(0.0, 2.0, 0.0), 1e-12),
            "the child attachment should have swung round: {:?}",
            poses[1].apply(v(2.0, 0.0, 0.0))
        );
        // With the child also turned, its own pivot still sits at the end of the
        // parent's arm: rotating a joint does not move the joint.
        let poses = rig.poses_from(&[quarter, quarter]);
        assert!(close(poses[1].apply(v(2.0, 0.0, 0.0)), v(0.0, 2.0, 0.0), 1e-12));
        // The tip sits 1 m beyond the child pivot. Both joints turned a quarter, so the
        // two rotations compose to half a turn about Z - but the tip also inherits where
        // the parent carried the pivot, so it lands at (-1, 2), not (-3, 0): the arm
        // points back along -X from a shoulder that is no longer at the origin.
        let tip = poses[1].apply(v(3.0, 0.0, 0.0));
        assert!(close(tip, v(-1.0, 2.0, 0.0), 1e-12), "got {tip:?}");
    }

    #[test]
    fn limits_stop_a_joint_that_is_asked_to_bend_too_far() {
        // A knee is a hinge. Driving it to 3 radians when the stop is at 2.4 has to give
        // 2.4, not 3 - otherwise every curve overshoot damages the silhouette.
        let rig = Rig::new(vec![
            Joint::revolute("knee", v(0.0, 0.0, 1.0), v(0.0, 0.0, 0.0)).limited(0.0, 2.4),
        ])
        .with_channel(Channel {
            joint: 0,
            keys: vec![(0.0, 0.0), (1.0, 3.0)],
            easing: Easing::Linear,
        });
        assert!((rig.values(1.0)[0] - 2.4).abs() < 1e-12);
        assert!((rig.values(0.0)[0] - 0.0).abs() < 1e-12);
    }

    #[test]
    fn keys_hold_at_the_ends_and_ease_in_between() {
        let channel = Channel {
            joint: 0,
            keys: vec![(1.0, 0.0), (3.0, 10.0)],
            easing: Easing::Linear,
        };
        // Before the first key and after the last: hold, do not extrapolate.
        assert_eq!(channel.sample(0.0), 0.0);
        assert_eq!(channel.sample(9.0), 10.0);
        // Linear halfway.
        assert!((channel.sample(2.0) - 5.0).abs() < 1e-12);
        // Smooth has to pass the same midpoint but start slower than linear.
        let smooth = Channel {
            easing: Easing::Smooth,
            ..channel.clone()
        };
        assert!((smooth.sample(2.0) - 5.0).abs() < 1e-12);
        assert!(smooth.sample(1.5) < channel.sample(1.5));
        assert!(smooth.sample(2.5) > channel.sample(2.5));
    }

    #[test]
    fn the_same_time_always_gives_the_same_pose() {
        // The renderer promises byte-identical frames; that promise is empty if the
        // animation feeding it drifts. Sampling out of order must not matter either.
        let rig = Rig::new(vec![
            Joint::revolute("hip", v(1.0, 0.0, 0.0), v(0.0, 0.0, 0.0)),
            Joint::revolute("knee", v(1.0, 0.0, 0.0), v(0.0, 0.0, -1.0)).child_of(0),
        ])
        .with_channel(Channel {
            joint: 0,
            keys: vec![(0.0, 0.0), (2.0, 1.5), (4.0, 0.0)],
            easing: Easing::Smooth,
        })
        .with_channel(Channel {
            joint: 1,
            keys: vec![(0.0, 0.2), (3.0, -1.1)],
            easing: Easing::Smooth,
        });
        assert!((rig.duration() - 4.0).abs() < 1e-12);
        let a = rig.poses(1.234);
        // Out of order, then back to the first time.
        let _ = rig.poses(3.9);
        let _ = rig.poses(0.1);
        let b = rig.poses(1.234);
        assert_eq!(a, b, "the pose drifted between evaluations");
    }

    #[test]
    fn a_prismatic_joint_slides_along_its_axis() {
        // Leg extension: travel of 0.4 m along +Z moves the part 0.4 m up, and its pivot
        // is not involved - a slide does not rotate anything.
        let rig = Rig::new(vec![Joint::prismatic("piston", v(0.0, 0.0, 1.0)).limited(-0.1, 0.5)]);
        let poses = rig.poses_from(&[0.4]);
        assert!(close(poses[0].apply(v(0.0, 0.0, 0.0)), v(0.0, 0.0, 0.4), 1e-12));
        // Out of limits clamps to the stop.
        let poses = rig.poses_from(&[0.9]);
        assert!(close(poses[0].apply(v(0.0, 0.0, 0.0)), v(0.0, 0.0, 0.5), 1e-12));
    }
}
