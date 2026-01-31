//! FFmpeg 相关类型定义

use serde::{Deserialize, Serialize};

/// FFmpeg 路径配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FFmpegConfig {
    /// FFmpeg 可执行文件路径
    pub ffmpeg_path: String,
    /// FFprobe 可执行文件路径
    pub ffprobe_path: String,
    /// 是否使用系统环境变量中的 FFmpeg
    pub use_system_path: bool,
    /// 是否已验证 FFmpeg 可用
    pub is_valid: bool,
    /// FFmpeg 版本信息
    pub version: Option<String>,
}

impl Default for FFmpegConfig {
    fn default() -> Self {
        Self {
            ffmpeg_path: String::new(),
            ffprobe_path: String::new(),
            use_system_path: true,
            is_valid: false,
            version: None,
        }
    }
}

/// FFmpeg 检测结果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FFmpegDetectionResult {
    pub found: bool,
    pub path: Option<String>,
    pub ffprobe_path: Option<String>,
    pub version: Option<String>,
    pub error: Option<String>,
}

/// 视频编码器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VideoEncoder {
    Libx264,
    Libx265,
    #[serde(rename = "libvpx-vp9")]
    LibvpxVp9,
    #[serde(rename = "libaom-av1")]
    LibaomAv1,
    Libsvtav1,
    H264Nvenc,
    HevcNvenc,
    H264Qsv,
    HevcQsv,
    Copy,
}

impl VideoEncoder {
    pub fn to_ffmpeg_string(&self) -> String {
        match self {
            Self::Libx264 => "libx264",
            Self::Libx265 => "libx265",
            Self::LibvpxVp9 => "libvpx-vp9",
            Self::LibaomAv1 => "libaom-av1",
            Self::Libsvtav1 => "libsvtav1",
            Self::H264Nvenc => "h264_nvenc",
            Self::HevcNvenc => "hevc_nvenc",
            Self::H264Qsv => "h264_qsv",
            Self::HevcQsv => "hevc_qsv",
            Self::Copy => "copy",
        }
        .to_string()
    }
}

/// 音频编码器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioEncoder {
    Aac,
    Libopus,
    Libmp3lame,
    #[serde(rename = "libfdk_aac")]
    LibfdkAac,
    Flac,
    Copy,
}

impl AudioEncoder {
    pub fn to_ffmpeg_string(&self) -> String {
        match self {
            Self::Aac => "aac",
            Self::Libopus => "libopus",
            Self::Libmp3lame => "libmp3lame",
            Self::LibfdkAac => "libfdk_aac",
            Self::Flac => "flac",
            Self::Copy => "copy",
        }
        .to_string()
    }
}

/// 视频容器格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContainerFormat {
    Mp4,
    Mkv,
    Webm,
    Mov,
    Avi,
    Flv,
    Ts,
}

impl ContainerFormat {
    /// 获取文件扩展名
    pub fn to_extension(&self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Webm => "webm",
            Self::Mov => "mov",
            Self::Avi => "avi",
            Self::Flv => "flv",
            Self::Ts => "ts",
        }
    }
}

/// 编码预设速度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EncoderPreset {
    Ultrafast,
    Superfast,
    Veryfast,
    Faster,
    Fast,
    Medium,
    Slow,
    Slower,
    Veryslow,
    Placebo,
}

impl Default for EncoderPreset {
    fn default() -> Self {
        Self::Medium
    }
}

impl std::fmt::Display for EncoderPreset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Ultrafast => "ultrafast",
            Self::Superfast => "superfast",
            Self::Veryfast => "veryfast",
            Self::Faster => "faster",
            Self::Fast => "fast",
            Self::Medium => "medium",
            Self::Slow => "slow",
            Self::Slower => "slower",
            Self::Veryslow => "veryslow",
            Self::Placebo => "placebo",
        };
        write!(f, "{}", s)
    }
}

/// 码率控制模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RateControlMode {
    Crf,
    Cbr,
    Vbr,
}

impl Default for RateControlMode {
    fn default() -> Self {
        Self::Crf
    }
}

/// 色彩空间
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorSpace {
    Bt709,
    Bt2020nc,
    Bt2020c,
    Smpte170m,
    Smpte240m,
}

/// 色彩传递特性
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ColorTransfer {
    Bt709,
    Smpte2084,
    #[serde(rename = "arib-std-b67")]
    AribStdB67,
    Linear,
    Srgb,
}

/// 色彩原色
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorPrimaries {
    Bt709,
    Bt2020,
    Smpte170m,
    Smpte240m,
}

/// 像素格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PixelFormat {
    Yuv420p,
    Yuv422p,
    Yuv444p,
    Yuv420p10le,
    Yuv422p10le,
    Yuv444p10le,
    Nv12,
    Rgb24,
}

impl Default for PixelFormat {
    fn default() -> Self {
        Self::Yuv420p
    }
}

impl std::fmt::Display for PixelFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Yuv420p => "yuv420p",
            Self::Yuv422p => "yuv422p",
            Self::Yuv444p => "yuv444p",
            Self::Yuv420p10le => "yuv420p10le",
            Self::Yuv422p10le => "yuv422p10le",
            Self::Yuv444p10le => "yuv444p10le",
            Self::Nv12 => "nv12",
            Self::Rgb24 => "rgb24",
        };
        write!(f, "{}", s)
    }
}

/// 缩放算法
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScaleAlgorithm {
    Bilinear,
    Bicubic,
    Lanczos,
    Spline,
    Neighbor,
}

impl Default for ScaleAlgorithm {
    fn default() -> Self {
        Self::Lanczos
    }
}

/// 缩放滤镜配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScaleFilter {
    pub enabled: bool,
    /// 目标宽度，-1 表示自动计算保持比例
    pub width: i32,
    /// 目标高度，-1 表示自动计算保持比例
    pub height: i32,
    /// 缩放算法
    pub algorithm: ScaleAlgorithm,
    /// 是否强制保持宽高比
    pub keep_aspect_ratio: bool,
}

/// 帧率滤镜配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FpsFilter {
    pub enabled: bool,
    /// 目标帧率
    pub fps: f32,
}

/// 裁剪滤镜配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CropFilter {
    pub enabled: bool,
    /// 裁剪宽度
    pub width: u32,
    /// 裁剪高度
    pub height: u32,
    /// 起始 X 坐标
    pub x: u32,
    /// 起始 Y 坐标
    pub y: u32,
}

/// 色彩空间转换滤镜
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorSpaceFilter {
    pub enabled: bool,
    /// 目标色彩空间
    pub color_space: Option<ColorSpace>,
    /// 目标传递特性
    pub color_transfer: Option<ColorTransfer>,
    /// 目标原色
    pub color_primaries: Option<ColorPrimaries>,
}

/// 去隔行滤镜
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeinterlaceFilter {
    pub enabled: bool,
    /// 去隔行模式
    pub mode: DeinterlaceMode,
}

/// 去隔行模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeinterlaceMode {
    Yadif,
    Bwdif,
}

impl Default for DeinterlaceMode {
    fn default() -> Self {
        Self::Yadif
    }
}

/// 视频滤镜配置
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoFilters {
    pub scale: Option<ScaleFilter>,
    pub fps: Option<FpsFilter>,
    pub crop: Option<CropFilter>,
    pub color_space: Option<ColorSpaceFilter>,
    pub deinterlace: Option<DeinterlaceFilter>,
}

impl VideoFilters {
    /// 生成 FFmpeg 滤镜字符串
    pub fn to_filter_string(&self) -> Option<String> {
        let mut filters = Vec::new();

        // 裁剪滤镜
        if let Some(crop) = &self.crop {
            if crop.enabled {
                filters.push(format!(
                    "crop={}:{}:{}:{}",
                    crop.width, crop.height, crop.x, crop.y
                ));
            }
        }

        // 缩放滤镜
        if let Some(scale) = &self.scale {
            if scale.enabled {
                let algo = match scale.algorithm {
                    ScaleAlgorithm::Bilinear => "bilinear",
                    ScaleAlgorithm::Bicubic => "bicubic",
                    ScaleAlgorithm::Lanczos => "lanczos",
                    ScaleAlgorithm::Spline => "spline",
                    ScaleAlgorithm::Neighbor => "neighbor",
                };
                if scale.keep_aspect_ratio {
                    filters.push(format!(
                        "scale={}:{}:flags={}:force_original_aspect_ratio=decrease",
                        scale.width, scale.height, algo
                    ));
                } else {
                    filters.push(format!(
                        "scale={}:{}:flags={}",
                        scale.width, scale.height, algo
                    ));
                }
            }
        }

        // 帧率滤镜
        if let Some(fps) = &self.fps {
            if fps.enabled {
                filters.push(format!("fps={}", fps.fps));
            }
        }

        // 去隔行滤镜
        if let Some(deint) = &self.deinterlace {
            if deint.enabled {
                let mode = match deint.mode {
                    DeinterlaceMode::Yadif => "yadif",
                    DeinterlaceMode::Bwdif => "bwdif",
                };
                filters.push(mode.to_string());
            }
        }

        if filters.is_empty() {
            None
        } else {
            Some(filters.join(","))
        }
    }
}
