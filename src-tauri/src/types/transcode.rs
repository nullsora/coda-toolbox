//! 转码配置相关类型定义

use serde::{Deserialize, Serialize};

use super::ffmpeg::ContainerFormat;
use super::task::{AudioEncodingOptions, VideoEncodingOptions};

/// 输出配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputConfig {
    /// 输出容器格式
    pub format: ContainerFormat,
    /// 文件后缀 (如 "_converted")
    pub suffix: String,
    /// 输出目录 (空则同源文件目录)
    pub output_dir: String,
    /// 是否添加时间戳
    pub use_timestamp: bool,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            format: ContainerFormat::Mp4,
            suffix: String::new(),
            output_dir: String::new(),
            use_timestamp: true,
        }
    }
}

/// 转码预设配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscodePreset {
    /// 预设唯一标识
    pub id: String,
    /// 预设名称
    pub name: String,
    /// 预设描述
    pub description: Option<String>,
    /// 输出配置
    pub output_config: OutputConfig,
    /// 视频编码选项
    pub video_options: VideoEncodingOptions,
    /// 音频编码选项
    pub audio_options: AudioEncodingOptions,
}

/// 完整转码配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscodeConfig {
    /// 输出配置
    pub output_config: OutputConfig,
    /// 视频编码选项
    pub video_options: VideoEncodingOptions,
    /// 音频编码选项
    pub audio_options: AudioEncodingOptions,
}

impl Default for TranscodeConfig {
    fn default() -> Self {
        Self {
            output_config: OutputConfig::default(),
            video_options: VideoEncodingOptions::default(),
            audio_options: AudioEncodingOptions::default(),
        }
    }
}

impl TranscodeConfig {
    /// 生成完整的 FFmpeg 命令参数
    pub fn to_ffmpeg_args(&self, input_path: &str, output_path: &str) -> Vec<String> {
        let mut args = vec![
            "-i".to_string(),
            input_path.to_string(),
            "-y".to_string(), // 覆盖输出文件
        ];

        // 添加视频编码参数
        args.extend(self.video_options.to_ffmpeg_args());

        // 添加音频编码参数
        args.extend(self.audio_options.to_ffmpeg_args());

        // 添加输出文件
        args.push(output_path.to_string());

        args
    }

    /// 生成输出文件路径
    pub fn generate_output_path(&self, input_path: &str) -> String {
        use std::path::Path;
        use std::time::{SystemTime, UNIX_EPOCH};

        let path = Path::new(input_path);
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let parent = path.parent().and_then(|p| p.to_str()).unwrap_or("");

        let output_dir = if self.output_config.output_dir.is_empty() {
            parent.to_string()
        } else {
            self.output_config.output_dir.clone()
        };

        let suffix = &self.output_config.suffix;
        let timestamp = if self.output_config.use_timestamp {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            format!("_{}", now)
        } else {
            String::new()
        };
        let ext = self.output_config.format.to_extension();

        if output_dir.is_empty() {
            format!("{}{}{}.{}", stem, suffix, timestamp, ext)
        } else {
            format!(
                "{}/{}{}{}.{}",
                output_dir.trim_end_matches(['/', '\\']),
                stem,
                suffix,
                timestamp,
                ext
            )
        }
    }
}

/// 转码配置存储（用于持久化）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscodeConfigStore {
    /// 当前配置
    pub current: TranscodeConfig,
    /// 保存的预设列表
    pub presets: Vec<TranscodePreset>,
}

/// 转码进度事件
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscodeProgress {
    /// 任务 ID
    pub task_id: String,
    /// 进度 (0-100)
    pub progress: f32,
    /// 当前帧
    pub frame: Option<u64>,
    /// 当前 FPS
    pub fps: Option<f32>,
    /// 当前时间
    pub time: Option<String>,
    /// 当前速度
    pub speed: Option<String>,
    /// 当前大小 (字节)
    pub size: Option<u64>,
    /// 码率
    pub bitrate: Option<String>,
}

/// 转码结果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscodeResult {
    /// 任务 ID
    pub task_id: String,
    /// 是否成功
    pub success: bool,
    /// 输出文件路径
    pub output_path: Option<String>,
    /// 输出文件大小
    pub output_size: Option<u64>,
    /// 错误信息
    pub error: Option<String>,
}
