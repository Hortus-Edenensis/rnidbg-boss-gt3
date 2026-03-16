use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::types::{TrajectoryPoint, TrajectorySummary};

#[derive(Debug, Clone, Copy)]
pub struct TrajectoryConfig {
    pub seed: u64,
    pub min_step_ms: u32,
    pub max_step_ms: u32,
    pub max_jitter_y: i32,
    pub overshoot_range: (i32, i32),
}

impl Default for TrajectoryConfig {
    fn default() -> Self {
        Self {
            seed: 0x5EED_B055,
            min_step_ms: 8,
            max_step_ms: 22,
            max_jitter_y: 3,
            overshoot_range: (3, 11),
        }
    }
}

pub fn generate_human_trajectory(
    target_x: u32,
    config: TrajectoryConfig,
) -> (Vec<TrajectoryPoint>, TrajectorySummary) {
    let mut rng = StdRng::seed_from_u64(config.seed);
    let overshoot = rng
        .gen_range(config.overshoot_range.0..=config.overshoot_range.1)
        .max(0) as u32;
    let overshoot_target = target_x.saturating_add(overshoot);
    let forward_steps = rng.gen_range(16..=28);
    let back_steps = rng.gen_range(3..=6);
    let mut points = Vec::with_capacity(forward_steps + back_steps + 1);
    let mut t_ms = 0u32;

    points.push(TrajectoryPoint { x: 0, y: 0, t_ms });

    for index in 1..=forward_steps {
        let progress = index as f32 / forward_steps as f32;
        let eased = 1.0 - (1.0 - progress).powf(2.1);
        let raw_x = (overshoot_target as f32 * eased).round() as i32;
        let y = rng.gen_range(-config.max_jitter_y..=config.max_jitter_y);
        t_ms += rng.gen_range(config.min_step_ms..=config.max_step_ms);
        points.push(TrajectoryPoint { x: raw_x, y, t_ms });
    }

    let pullback_start = points
        .last()
        .map(|point| point.x)
        .unwrap_or(overshoot_target as i32);
    for index in 1..=back_steps {
        let progress = index as f32 / back_steps as f32;
        let raw_x = pullback_start as f32 + (target_x as f32 - pullback_start as f32) * progress;
        let y = rng.gen_range(-1..=1);
        t_ms += rng.gen_range(config.min_step_ms..=config.max_step_ms + 8);
        points.push(TrajectoryPoint {
            x: raw_x.round() as i32,
            y,
            t_ms,
        });
    }

    if points.last().map(|point| point.x) != Some(target_x as i32) {
        t_ms += rng.gen_range(config.min_step_ms..=config.max_step_ms);
        points.push(TrajectoryPoint {
            x: target_x as i32,
            y: 0,
            t_ms,
        });
    }

    let summary = TrajectorySummary {
        seed: config.seed,
        point_count: points.len(),
        target_x,
        overshoot_x: overshoot as i32,
        total_duration_ms: t_ms,
        final_x: points.last().map(|point| point.x).unwrap_or_default(),
    };
    (points, summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trajectory_reaches_target() {
        let (points, summary) = generate_human_trajectory(138, TrajectoryConfig::default());
        assert!(!points.is_empty());
        assert_eq!(summary.final_x, 138);
        assert!(summary.point_count >= 10);
        assert!(summary.total_duration_ms > 0);
    }
}
