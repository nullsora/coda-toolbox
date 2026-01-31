/**
 * 任务相关类型定义
 */

import type {
  AudioEncoder,
  ContainerFormat,
  EncoderPreset,
  PixelFormat,
  RateControlMode,
  VideoEncoder,
  VideoFilters
} from './ffmpeg'

/** 任务状态 */
export type TaskStatus = 'pending' | 'running' | 'paused' | 'completed' | 'failed' | 'cancelled'

/** 任务优先级 */
export type TaskPriority = 'low' | 'normal' | 'high'

/** 视频编码参数 */
export interface VideoEncodingOptions {
  /** 视频编码器 */
  encoder: VideoEncoder
  /** 编码预设 */
  preset: EncoderPreset
  /** 码率控制模式 */
  rateControl: RateControlMode
  /** CRF 值 (用于 CRF 模式, 0-51) */
  crf: number
  /** 目标码率 (kbps, 用于 CBR/VBR) */
  bitrate?: number
  /** 最大码率 (kbps, 用于 VBR) */
  maxBitrate?: number
  /** 缓冲区大小 (kbps) */
  bufferSize?: number
  /** 像素格式 */
  pixelFormat: PixelFormat
  /** 视频滤镜配置 */
  filters: VideoFilters
}

/** 响度均衡配置 */
export interface LoudnormConfig {
  /** 是否启用响度均衡 */
  enabled: boolean
  /** 目标响度 (LUFS, 范围 -70 到 -5, 推荐 -24 用于广播, -14 用于流媒体) */
  targetLufs: number
  /** 响度范围 (LU, 范围 1 到 50, 推荐 7) */
  loudnessRange: number
  /** 真实峰值 (dBTP, 范围 -9 到 0, 推荐 -2) */
  truePeak: number
}

/** 音频编码参数 */
export interface AudioEncodingOptions {
  /** 音频编码器 */
  encoder: AudioEncoder
  /** 码率 (kbps) */
  bitrate: number
  /** 采样率 (Hz) */
  sampleRate?: number
  /** 声道数 */
  channels?: number
  /** 响度均衡配置 */
  loudnorm?: LoudnormConfig
}

/** 转码任务 */
export interface TranscodeTask {
  /** 任务唯一标识 */
  id: string
  /** 任务名称 */
  name: string
  /** 输入文件路径 */
  inputPath: string
  /** 输出文件路径 */
  outputPath: string
  /** 输出容器格式 */
  format: ContainerFormat
  /** 视频编码选项 */
  videoOptions: VideoEncodingOptions
  /** 音频编码选项 */
  audioOptions: AudioEncodingOptions
  /** 任务状态 */
  status: TaskStatus
  /** 任务优先级 */
  priority: TaskPriority
  /** 进度 (0-100) */
  progress: number
  /** 当前处理速度 */
  speed?: string
  /** 预计剩余时间 (秒) */
  eta?: number
  /** 输出文件大小 (字节) */
  outputSize?: number
  /** 创建时间 */
  createdAt: number
  /** 开始时间 */
  startedAt?: number
  /** 完成时间 */
  completedAt?: number
  /** 错误信息 */
  error?: string
}

/** 任务队列配置 */
export interface QueueConfig {
  /** 最大并发任务数 */
  maxConcurrent: number
  /** 任务完成后是否自动开始下一个 */
  autoStart: boolean
  /** 失败后是否自动重试 */
  autoRetry: boolean
  /** 最大重试次数 */
  maxRetries: number
}
