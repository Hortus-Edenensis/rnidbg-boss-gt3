use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use reqwest::header::{HeaderMap, HeaderValue, REFERER, USER_AGENT};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::call_chain::boss_apk_gt3_call_chain;
use crate::image_solver::{solve_slider_offset_from_bytes, EdgeConfig};
use crate::trajectory::{generate_human_trajectory, TrajectoryConfig};
use crate::types::{BossGt3CallChainReport, SliderSolveReport, TrajectoryPoint, TrajectorySummary};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Gt3ImageSource {
    Url(String),
    Path(PathBuf),
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Gt3PipelineFetchConfig {
    pub user_agent: Option<String>,
    pub referer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gt3PipelineRequest {
    pub background: Gt3ImageSource,
    pub slider: Gt3ImageSource,
    pub fetch: Gt3PipelineFetchConfig,
    pub edge_low_threshold: Option<f32>,
    pub edge_high_threshold: Option<f32>,
    pub trajectory_seed: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Gt3PipelineReport {
    pub call_chain: BossGt3CallChainReport,
    pub image_solver: SliderSolveReport,
    pub trajectory_points: Vec<TrajectoryPoint>,
    pub trajectory_summary: TrajectorySummary,
    pub summary: Value,
}

pub async fn run_pipeline(request: Gt3PipelineRequest) -> Result<Gt3PipelineReport> {
    let headers = build_headers(&request.fetch)?;
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .context("failed to build async GT3 client")?;

    let (background_bytes, slider_bytes) = tokio::try_join!(
        load_image_source(&client, &request.background),
        load_image_source(&client, &request.slider)
    )?;

    let edge_config = EdgeConfig {
        low_threshold: request
            .edge_low_threshold
            .unwrap_or(EdgeConfig::default().low_threshold),
        high_threshold: request
            .edge_high_threshold
            .unwrap_or(EdgeConfig::default().high_threshold),
    };
    let solve_report =
        solve_slider_offset_from_bytes(&background_bytes, &slider_bytes, edge_config)?;

    let mut trajectory_config = TrajectoryConfig::default();
    if let Some(seed) = request.trajectory_seed {
        trajectory_config.seed = seed;
    }
    let (trajectory_points, trajectory_summary) =
        generate_human_trajectory(solve_report.offset_x, trajectory_config);

    let source_report = json!({
        "background": describe_source(&request.background),
        "slider": describe_source(&request.slider),
    });
    let summary = json!({
        "mode": "web_image_pipeline",
        "source": source_report,
        "libraries": {
            "image": "decode bytes and convert to luma/rgba",
            "imageproc": "canny edge extraction",
            "rand": "trajectory jitter/overshoot/pullback",
            "serde_json": "summary and track serialization",
            "reqwest_tokio": "concurrent background/slider fetch",
        },
        "offset_x": solve_report.offset_x,
        "confidence": solve_report.confidence,
        "trajectory_points": trajectory_summary.point_count,
        "trajectory_duration_ms": trajectory_summary.total_duration_ms,
        "apk_boundary": "Boss APK only owns gettype -> provider select -> GT3 SDK callback -> captcha/validate. Image matching belongs to a Web-style local analysis pipeline.",
    });

    Ok(Gt3PipelineReport {
        call_chain: boss_apk_gt3_call_chain(),
        image_solver: solve_report,
        trajectory_points,
        trajectory_summary,
        summary,
    })
}

pub fn run_pipeline_blocking(request: Gt3PipelineRequest) -> Result<Gt3PipelineReport> {
    let runtime = tokio::runtime::Runtime::new().context("failed to create tokio runtime")?;
    runtime.block_on(run_pipeline(request))
}

async fn load_image_source(client: &reqwest::Client, source: &Gt3ImageSource) -> Result<Vec<u8>> {
    match source {
        Gt3ImageSource::Url(url) => {
            let response = client
                .get(url)
                .send()
                .await
                .with_context(|| format!("failed to fetch image: {url}"))?;
            let status = response.status();
            if !status.is_success() {
                return Err(anyhow!("failed to fetch image: {url} -> HTTP {status}"));
            }
            let bytes = response
                .bytes()
                .await
                .with_context(|| format!("failed to read image bytes: {url}"))?;
            Ok(bytes.to_vec())
        }
        Gt3ImageSource::Path(path) => tokio::fs::read(path)
            .await
            .with_context(|| format!("failed to read image file: {}", path.display())),
    }
}

fn build_headers(config: &Gt3PipelineFetchConfig) -> Result<HeaderMap> {
    let mut headers = HeaderMap::new();
    if let Some(user_agent) = config
        .user_agent
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        headers.insert(
            USER_AGENT,
            HeaderValue::from_str(user_agent).context("invalid user-agent header")?,
        );
    }
    if let Some(referer) = config
        .referer
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        headers.insert(
            REFERER,
            HeaderValue::from_str(referer).context("invalid referer header")?,
        );
    }
    Ok(headers)
}

fn describe_source(source: &Gt3ImageSource) -> Value {
    match source {
        Gt3ImageSource::Url(url) => json!({ "type": "url", "value": url }),
        Gt3ImageSource::Path(path) => {
            json!({ "type": "path", "value": path.display().to_string() })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    #[test]
    fn blocking_pipeline_solves_synthetic_input() {
        let mut bg: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(220, 100, Rgba([240, 240, 240, 255]));
        for y in 20..80 {
            bg.put_pixel(120, y, Rgba([20, 20, 20, 255]));
            bg.put_pixel(121, y, Rgba([20, 20, 20, 255]));
            bg.put_pixel(122, y, Rgba([20, 20, 20, 255]));
        }
        let mut slider: ImageBuffer<Rgba<u8>, Vec<u8>> =
            ImageBuffer::from_pixel(60, 100, Rgba([0, 0, 0, 0]));
        for y in 20..80 {
            slider.put_pixel(10, y, Rgba([20, 20, 20, 255]));
            slider.put_pixel(11, y, Rgba([20, 20, 20, 255]));
            slider.put_pixel(12, y, Rgba([20, 20, 20, 255]));
        }

        let bg_path = std::env::temp_dir().join("rnidbg_boss_gt3_bg.png");
        let slider_path = std::env::temp_dir().join("rnidbg_boss_gt3_slider.png");
        bg.save(&bg_path).expect("save bg");
        slider.save(&slider_path).expect("save slider");

        let report = run_pipeline_blocking(Gt3PipelineRequest {
            background: Gt3ImageSource::Path(bg_path.clone()),
            slider: Gt3ImageSource::Path(slider_path.clone()),
            fetch: Gt3PipelineFetchConfig::default(),
            edge_low_threshold: None,
            edge_high_threshold: None,
            trajectory_seed: Some(123),
        })
        .expect("run pipeline");

        assert!((119..=121).contains(&report.image_solver.offset_x));
        assert!(report.image_solver.confidence > 0.5);
        assert_eq!(
            report.trajectory_summary.final_x,
            report.image_solver.offset_x as i32
        );

        let _ = std::fs::remove_file(bg_path);
        let _ = std::fs::remove_file(slider_path);
    }
}
