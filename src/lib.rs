pub mod call_chain;
pub mod image_solver;
pub mod pipeline;
pub mod trajectory;
pub mod types;

pub use call_chain::{boss_apk_gt3_call_chain, boss_apk_gt3_call_chain_markdown};
pub use image_solver::{
    solve_slider_offset_from_bytes, solve_slider_offset_from_paths, EdgeConfig,
};
pub use pipeline::{
    run_pipeline, run_pipeline_blocking, Gt3ImageSource, Gt3PipelineFetchConfig, Gt3PipelineReport,
    Gt3PipelineRequest,
};
pub use trajectory::{generate_human_trajectory, TrajectoryConfig};
pub use types::{
    BossGt3CallChainReport, BossGt3CallChainStep, SliderSolveReport, TrajectoryPoint,
    TrajectorySummary,
};
