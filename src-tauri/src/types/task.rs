//! 任务相关类型定义

use serde::{Deserialize, Serialize};

use super::ffmpeg::{
    AudioEncoder, ContainerFormat, EncoderPreset, PixelFormat, RateControlMode, VideoEncoder,
    VideoFilters,
};

/// 任务状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Pending,
    Running,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

impl Default for TaskStatus {
    fn default() -> Self {
        Self::Pending
    }
}

/// 任务优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskPriority {
    Low,
    Normal,
    High,
}

impl Default for TaskPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// 视频编码参数
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoEncodingOptions {
    /// 视频编码器
    pub encoder: VideoEncoder,
    /// 编码预设
    pub preset: EncoderPreset,
    /// 码率控制模式
    pub rate_control: RateControlMode,
    /// CRF 值 (0-51)
    pub crf: u8,
    /// 目标码率 (kbps)
    pub bitrate: Option<u32>,
    /// 最大码率 (kbps)
    pub max_bitrate: Option<u32>,
    /// 缓冲区大小 (kbps)
    pub buffer_size: Option<u32>,
    /// 像素格式
    pub pixel_format: PixelFormat,
    /// 视频滤镜配置
    pub filters: VideoFilters,
}

impl Default for VideoEncodingOptions {
    fn default() -> Self {
        Self {
            encoder: VideoEncoder::Libx264,
            preset: EncoderPreset::Medium,
            rate_control: RateControlMode::Crf,
            crf: 23,
            bitrate: None,
            max_bitrate: None,
            buffer_size: None,
            pixel_format: PixelFormat::Yuv420p,
            filters: VideoFilters::default(),
        }
    }
}

impl VideoEncodingOptions {
    /// 生成 FFmpeg 视频编码参数
    pub fn to_ffmpeg_args(&self) -> Vec<String> {
        let mut args = Vec::new();

        // 如果是复制模式，只需要 -c:v copy
        if matches!(self.encoder, VideoEncoder::Copy) {
            args.push("-c:v".to_string());
            args.push("copy".to_string());
            return args;
        }

        // 编码器
        args.push("-c:v".to_string());
        args.push(self.encoder.to_ffmpeg_string());

        // 预设 (仅适用于 x264/x265)
        match self.encoder {
            VideoEncoder::Libx264 | VideoEncoder::Libx265 => {
                args.push("-preset".to_string());
                args.push(self.preset.to_string());
            }
            _ => {}
        }

        // 码率控制
        match self.rate_control {
            RateControlMode::Crf => {
                args.push("-crf".to_string());
                args.push(self.crf.to_string());
            }
            RateControlMode::Cbr => {
                if let Some(bitrate) = self.bitrate {
                    args.push("-b:v".to_string());
                    args.push(format!("{}k", bitrate));
                    args.push("-maxrate".to_string());
                    args.push(format!("{}k", bitrate));
                    if let Some(buf) = self.buffer_size {
                        args.push("-bufsize".to_string());
                        args.push(format!("{}k", buf));
                    }
                }
            }
            RateControlMode::Vbr => {
                if let Some(bitrate) = self.bitrate {
                    args.push("-b:v".to_string());
                    args.push(format!("{}k", bitrate));
                }
                if let Some(max) = self.max_bitrate {
                    args.push("-maxrate".to_string());
                    args.push(format!("{}k", max));
                }
                if let Some(buf) = self.buffer_size {
                    args.push("-bufsize".to_string());
                    args.push(format!("{}k", buf));
                }
            }
        }

        // 像素格式
        args.push("-pix_fmt".to_string());
        args.push(self.pixel_format.to_string());

        // 滤镜
        if let Some(filter_str) = self.filters.to_filter_string() {
            args.push("-vf".to_string());
            args.push(filter_str);
        }

        args
    }
}

/// 响度均衡配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoudnormConfig {
    /// 是否启用响度均衡
    pub enabled: bool,
    /// 目标响度 (LUFS, 范围 -70 到 -5, 推荐 -24 用于广播, -14 用于流媒体)
    pub target_lufs: f32,
    /// 响度范围 (LU, 范围 1 到 50, 推荐 7)
    pub loudness_range: f32,
    /// 真实峰值 (dBTP, 范围 -9 到 0, 推荐 -2)
    pub true_peak: f32,
}

impl Default for LoudnormConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            target_lufs: -14.0,
            loudness_range: 7.0,
            true_peak: -2.0,
        }
    }
}

impl LoudnormConfig {
    /// 生成 FFmpeg loudnorm 滤镜字符串
    pub fn to_filter_string(&self) -> Option<String> {
        if !self.enabled {
            return None;
        }
        Some(format!(
            "loudnorm=I={}:LRA={}:TP={}",
            self.target_lufs, self.loudness_range, self.true_peak
        ))
    }
}

/// 音频编码参数
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioEncodingOptions {
    /// 音频编码器
    pub encoder: AudioEncoder,
    /// 码率 (kbps)
    pub bitrate: u32,
    /// 采样率 (Hz)
    pub sample_rate: Option<u32>,
    /// 声道数
    pub channels: Option<u8>,
    /// 响度均衡配置
    pub loudnorm: Option<LoudnormConfig>,
}

impl Default for AudioEncodingOptions {
    fn default() -> Self {
        Self {
            encoder: AudioEncoder::Aac,
            bitrate: 128,
            sample_rate: Some(48000),
            channels: Some(2),
            loudnorm: None,
        }
    }
}

impl AudioEncodingOptions {
    /// 生成 FFmpeg 音频编码参数
    pub fn to_ffmpeg_args(&self) -> Vec<String> {
        let mut args = Vec::new();

        // 如果是复制模式
        if matches!(self.encoder, AudioEncoder::Copy) {
            args.push("-c:a".to_string());
            args.push("copy".to_string());
            return args;
        }

        // 音频滤镜 (响度均衡)
        if let Some(loudnorm) = &self.loudnorm {
            if let Some(filter) = loudnorm.to_filter_string() {
                args.push("-af".to_string());
                args.push(filter);
            }
        }

        // 编码器
        args.push("-c:a".to_string());
        args.push(self.encoder.to_ffmpeg_string());

        // 码率
        args.push("-b:a".to_string());
        args.push(format!("{}k", self.bitrate));

        // 采样率
        if let Some(sr) = self.sample_rate {
            args.push("-ar".to_string());
            args.push(sr.to_string());
        }

        // 声道数
        if let Some(ch) = self.channels {
            args.push("-ac".to_string());
            args.push(ch.to_string());
        }

        args
    }
}

/// 转码任务
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscodeTask {
    /// 任务唯一标识
    pub id: String,
    /// 任务名称
    pub name: String,
    /// 输入文件路径
    pub input_path: String,
    /// 输出文件路径
    pub output_path: String,
    /// 输出容器格式
    pub format: ContainerFormat,
    /// 视频编码选项
    pub video_options: VideoEncodingOptions,
    /// 音频编码选项
    pub audio_options: AudioEncodingOptions,
    /// 任务状态
    pub status: TaskStatus,
    /// 任务优先级
    pub priority: TaskPriority,
    /// 进度 (0-100)
    pub progress: f32,
    /// 当前处理速度
    pub speed: Option<String>,
    /// 预计剩余时间 (秒)
    pub eta: Option<u64>,
    /// 输出文件大小 (字节)
    pub output_size: Option<u64>,
    /// 创建时间 (Unix 时间戳毫秒)
    pub created_at: u64,
    /// 开始时间
    pub started_at: Option<u64>,
    /// 完成时间
    pub completed_at: Option<u64>,
    /// 错误信息
    pub error: Option<String>,
}

/// 任务队列配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueConfig {
    /// 最大并发任务数
    pub max_concurrent: u8,
    /// 任务完成后是否自动开始下一个
    pub auto_start: bool,
    /// 失败后是否自动重试
    pub auto_retry: bool,
    /// 最大重试次数
    pub max_retries: u8,
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self {
            max_concurrent: 1,
            auto_start: true,
            auto_retry: false,
            max_retries: 2,
        }
    }
}
