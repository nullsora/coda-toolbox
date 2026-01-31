//! FFmpeg 检测和执行模块

use std::process::Command;

use crate::types::{FFmpegConfig, FFmpegDetectionResult};

/// FFmpeg 管理器
pub struct FFmpegManager {
    config: FFmpegConfig,
}

impl FFmpegManager {
    pub fn new() -> Self {
        Self {
            config: FFmpegConfig::default(),
        }
    }

    /// 检测系统环境变量中的 FFmpeg
    pub fn detect_system_ffmpeg() -> FFmpegDetectionResult {
        // 尝试运行 ffmpeg -version
        match Command::new("ffmpeg").arg("-version").output() {
            Ok(output) => {
                if output.status.success() {
                    let version_output = String::from_utf8_lossy(&output.stdout);
                    let version = Self::parse_version(&version_output);

                    // 获取 ffmpeg 路径
                    let path = Self::get_executable_path("ffmpeg");

                    // 获取 ffprobe 路径
                    let ffprobe_path = Self::get_executable_path("ffprobe");

                    FFmpegDetectionResult {
                        found: true,
                        path,
                        ffprobe_path,
                        version: Some(version),
                        error: None,
                    }
                } else {
                    FFmpegDetectionResult {
                        found: false,
                        path: None,
                        ffprobe_path: None,
                        version: None,
                        error: Some("FFmpeg 执行失败".to_string()),
                    }
                }
            }
            Err(e) => FFmpegDetectionResult {
                found: false,
                path: None,
                ffprobe_path: None,
                version: None,
                error: Some(format!("未找到 FFmpeg: {}", e)),
            },
        }
    }

    /// 验证自定义 FFmpeg 路径
    pub fn validate_ffmpeg_path(ffmpeg_path: &str, ffprobe_path: &str) -> FFmpegDetectionResult {
        // 验证 ffmpeg
        match Command::new(ffmpeg_path).arg("-version").output() {
            Ok(output) => {
                if output.status.success() {
                    let version_output = String::from_utf8_lossy(&output.stdout);
                    let version = Self::parse_version(&version_output);

                    // 验证 ffprobe (如果提供)
                    if !ffprobe_path.is_empty() {
                        if let Err(e) = Command::new(ffprobe_path).arg("-version").output() {
                            return FFmpegDetectionResult {
                                found: false,
                                path: None,
                                ffprobe_path: None,
                                version: None,
                                error: Some(format!("FFprobe 路径无效: {}", e)),
                            };
                        }
                    }

                    FFmpegDetectionResult {
                        found: true,
                        path: Some(ffmpeg_path.to_string()),
                        ffprobe_path: Some(ffprobe_path.to_string()),
                        version: Some(version),
                        error: None,
                    }
                } else {
                    FFmpegDetectionResult {
                        found: false,
                        path: None,
                        ffprobe_path: None,
                        version: None,
                        error: Some("FFmpeg 执行失败".to_string()),
                    }
                }
            }
            Err(e) => FFmpegDetectionResult {
                found: false,
                path: None,
                ffprobe_path: None,
                version: None,
                error: Some(format!("FFmpeg 路径无效: {}", e)),
            },
        }
    }

    /// 从输出中解析 FFmpeg 版本
    fn parse_version(output: &str) -> String {
        // ffmpeg version 5.1.2 Copyright (c) ...
        output
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(2).map(|v| v.to_string()))
            .unwrap_or_else(|| "unknown".to_string())
    }

    /// 获取可执行文件的完整路径
    #[cfg(target_os = "windows")]
    fn get_executable_path(name: &str) -> Option<String> {
        Command::new("where")
            .arg(name)
            .output()
            .ok()
            .and_then(|output| {
                if output.status.success() {
                    String::from_utf8_lossy(&output.stdout)
                        .lines()
                        .next()
                        .map(|s| s.trim().to_string())
                } else {
                    None
                }
            })
    }

    #[cfg(not(target_os = "windows"))]
    fn get_executable_path(name: &str) -> Option<String> {
        Command::new("which")
            .arg(name)
            .output()
            .ok()
            .and_then(|output| {
                if output.status.success() {
                    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
                } else {
                    None
                }
            })
    }

    /// 获取当前配置
    pub fn config(&self) -> &FFmpegConfig {
        &self.config
    }

    /// 更新配置
    pub fn update_config(&mut self, config: FFmpegConfig) {
        self.config = config;
    }
}

impl Default for FFmpegManager {
    fn default() -> Self {
        Self::new()
    }
}
