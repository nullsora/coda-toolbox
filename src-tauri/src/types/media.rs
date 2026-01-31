//! 媒体信息类型定义

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 视频流信息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoStreamInfo {
    pub index: u32,
    pub codec: String,
    pub codec_long_name: String,
    pub profile: Option<String>,
    pub width: u32,
    pub height: u32,
    pub display_aspect_ratio: String,
    pub pixel_format: String,
    pub frame_rate: f64,
    pub bitrate: Option<u64>,
    pub duration: f64,
    pub language: Option<String>,
    pub title: Option<String>,
}

/// 音频流信息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioStreamInfo {
    pub index: u32,
    pub codec: String,
    pub codec_long_name: String,
    pub sample_rate: u32,
    pub channels: u8,
    pub channel_layout: String,
    pub bitrate: Option<u64>,
    pub duration: f64,
    pub language: Option<String>,
    pub title: Option<String>,
}

/// 字幕流信息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleStreamInfo {
    pub index: u32,
    pub codec: String,
    pub language: Option<String>,
    pub title: Option<String>,
}

/// 媒体文件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    /// 文件路径
    pub file_path: String,
    /// 文件名
    pub file_name: String,
    /// 文件大小 (字节)
    pub file_size: u64,
    /// 容器格式
    pub format: String,
    /// 格式长名称
    pub format_long_name: String,
    /// 总时长 (秒)
    pub duration: f64,
    /// 总码率 (bps)
    pub bitrate: u64,
    /// 视频流列表
    pub video_streams: Vec<VideoStreamInfo>,
    /// 音频流列表
    pub audio_streams: Vec<AudioStreamInfo>,
    /// 字幕流列表
    pub subtitle_streams: Vec<SubtitleStreamInfo>,
    /// 元数据
    pub metadata: HashMap<String, String>,
}
