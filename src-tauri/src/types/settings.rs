//! 应用配置类型定义

use serde::{Deserialize, Serialize};

use super::ffmpeg::FFmpegConfig;
use super::task::QueueConfig;

/// 主题模式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    Light,
    Dark,
    System,
}

impl Default for ThemeMode {
    fn default() -> Self {
        Self::System
    }
}

/// 语言
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "zh-CN")]
    ZhCN,
    #[serde(rename = "en-US")]
    EnUS,
}

impl Default for Language {
    fn default() -> Self {
        Self::ZhCN
    }
}

/// 界面设置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UISettings {
    /// 主题模式
    pub theme: ThemeMode,
    /// 语言
    pub language: Language,
    /// 是否显示任务详情面板
    pub show_task_details: bool,
    /// 是否显示控制台日志
    pub show_console: bool,
}

impl Default for UISettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            language: Language::ZhCN,
            show_task_details: true,
            show_console: false,
        }
    }
}

/// 文件已存在时的处理方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExistingFileAction {
    Overwrite,
    Rename,
    Skip,
    Ask,
}

impl Default for ExistingFileAction {
    fn default() -> Self {
        Self::Rename
    }
}

/// 输出设置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputSettings {
    /// 默认输出目录
    pub default_output_dir: String,
    /// 输出文件命名规则
    pub naming_pattern: String,
    /// 文件已存在时的处理方式
    pub existing_file_action: ExistingFileAction,
    /// 任务完成后是否删除源文件
    pub delete_source_on_complete: bool,
}

impl Default for OutputSettings {
    fn default() -> Self {
        Self {
            default_output_dir: String::new(),
            naming_pattern: "{name}_output".to_string(),
            existing_file_action: ExistingFileAction::Rename,
            delete_source_on_complete: false,
        }
    }
}

/// 应用设置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// FFmpeg 配置
    pub ffmpeg: FFmpegConfig,
    /// 队列配置
    pub queue: QueueConfig,
    /// 界面设置
    pub ui: UISettings,
    /// 输出设置
    pub output: OutputSettings,
}
