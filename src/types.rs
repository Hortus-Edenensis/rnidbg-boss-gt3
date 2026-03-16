use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct BossGt3CallChainStep {
    pub stage: &'static str,
    pub java_entry: &'static str,
    pub dex_evidence: &'static str,
    pub endpoint: Option<&'static str>,
    pub input: &'static str,
    pub output: &'static str,
    pub note: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct BossGt3CallChainReport {
    pub provider: &'static str,
    pub sdk_version: &'static str,
    pub signer_boundary: &'static str,
    pub steps: Vec<BossGt3CallChainStep>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SliderSolveReport {
    pub image_width: u32,
    pub image_height: u32,
    pub slider_width: u32,
    pub slider_height: u32,
    pub offset_x: u32,
    pub best_score: u32,
    pub max_score: u32,
    pub confidence: f32,
    pub edge_pixels: u32,
    pub crop_left: u32,
    pub crop_top: u32,
    pub crop_width: u32,
    pub crop_height: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrajectoryPoint {
    pub x: i32,
    pub y: i32,
    pub t_ms: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrajectorySummary {
    pub seed: u64,
    pub point_count: usize,
    pub target_x: u32,
    pub overshoot_x: i32,
    pub total_duration_ms: u32,
    pub final_x: i32,
}
