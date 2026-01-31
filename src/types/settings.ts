/**
 * 应用配置类型定义
 */

import type { QueueConfig } from './task'
import type { FFmpegConfig } from './ffmpeg'

/** 主题模式 */
export type ThemeMode = 'light' | 'dark' | 'system'

/** 语言 */
export type Language = 'zh-CN' | 'en-US'

/** 界面设置 */
export interface UISettings {
  /** 主题模式 */
  theme: ThemeMode
  /** 语言 */
  language: Language
  /** 是否显示任务详情面板 */
  showTaskDetails: boolean
  /** 是否显示控制台日志 */
  showConsole: boolean
}

/** 输出设置 */
export interface OutputSettings {
  /** 默认输出目录 */
  defaultOutputDir: string
  /** 输出文件命名规则 */
  namingPattern: string
  /** 文件已存在时的处理方式 */
  existingFileAction: 'overwrite' | 'rename' | 'skip' | 'ask'
  /** 任务完成后是否删除源文件 */
  deleteSourceOnComplete: boolean
}

/** 应用设置 */
export interface AppSettings {
  /** FFmpeg 配置 */
  ffmpeg: FFmpegConfig
  /** 队列配置 */
  queue: QueueConfig
  /** 界面设置 */
  ui: UISettings
  /** 输出设置 */
  output: OutputSettings
}

/** 预设配置 */
export interface EncodingPreset {
  /** 预设 ID */
  id: string
  /** 预设名称 */
  name: string
  /** 预设描述 */
  description?: string
  /** 是否为系统预设 */
  isBuiltIn: boolean
  /** 视频编码选项 */
  videoOptions: import('./task').VideoEncodingOptions
  /** 音频编码选项 */
  audioOptions: import('./task').AudioEncodingOptions
  /** 输出格式 */
  format: import('./ffmpeg').ContainerFormat
}
