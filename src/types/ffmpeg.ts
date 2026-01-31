/**
 * FFmpeg 相关类型定义
 */

/** FFmpeg 路径配置 */
export interface FFmpegConfig {
  /** FFmpeg 可执行文件路径 */
  ffmpegPath: string
  /** FFprobe 可执行文件路径 */
  ffprobePath: string
  /** 是否使用系统环境变量中的 FFmpeg */
  useSystemPath: boolean
  /** 是否已验证 FFmpeg 可用 */
  isValid: boolean
  /** FFmpeg 版本信息 */
  version?: string
}

/** FFmpeg 检测结果 */
export interface FFmpegDetectionResult {
  found: boolean
  path?: string
  ffprobePath?: string
  version?: string
  error?: string
}

/** 视频编码器类型 */
export type VideoEncoder =
  | 'libx264'
  | 'libx265'
  | 'libvpx-vp9'
  | 'libaom-av1'
  | 'libsvtav1'
  | 'h264_nvenc'
  | 'hevc_nvenc'
  | 'h264_qsv'
  | 'hevc_qsv'
  | 'copy'

/** 音频编码器类型 */
export type AudioEncoder =
  | 'aac'
  | 'libopus'
  | 'libmp3lame'
  | 'libfdk_aac'
  | 'flac'
  | 'pcm_s16le'
  | 'libvorbis'
  | 'copy'

/** 容器格式 (包含视频和音频格式) */
export type ContainerFormat =
  | 'mp4'
  | 'mkv'
  | 'webm'
  | 'mov'
  | 'avi'
  | 'flv'
  | 'ts'
  | 'mp3'
  | 'm4a'
  | 'flac'
  | 'wav'
  | 'ogg'
  | 'opus'

/** 预设速度 */
export type EncoderPreset =
  | 'ultrafast'
  | 'superfast'
  | 'veryfast'
  | 'faster'
  | 'fast'
  | 'medium'
  | 'slow'
  | 'slower'
  | 'veryslow'
  | 'placebo'

/** 码率控制模式 */
export type RateControlMode = 'crf' | 'cbr' | 'vbr'

/** 色彩空间 */
export type ColorSpace = 'bt709' | 'bt2020nc' | 'bt2020c' | 'smpte170m' | 'smpte240m'

/** 色彩传递特性 */
export type ColorTransfer = 'bt709' | 'smpte2084' | 'arib-std-b67' | 'linear' | 'srgb'

/** 色彩原色 */
export type ColorPrimaries = 'bt709' | 'bt2020' | 'smpte170m' | 'smpte240m'

/** 像素格式 */
export type PixelFormat = 
  | 'yuv420p' 
  | 'yuv422p' 
  | 'yuv444p' 
  | 'yuv420p10le' 
  | 'yuv422p10le' 
  | 'yuv444p10le'
  | 'nv12'
  | 'rgb24'

/** 缩放算法 */
export type ScaleAlgorithm = 
  | 'bilinear' 
  | 'bicubic' 
  | 'lanczos' 
  | 'spline' 
  | 'neighbor'

/** 缩放滤镜配置 */
export interface ScaleFilter {
  enabled: boolean
  /** 目标宽度，-1 表示自动计算保持比例 */
  width: number
  /** 目标高度，-1 表示自动计算保持比例 */
  height: number
  /** 缩放算法 */
  algorithm: ScaleAlgorithm
  /** 是否强制保持宽高比 */
  keepAspectRatio: boolean
}

/** 帧率滤镜配置 */
export interface FpsFilter {
  enabled: boolean
  /** 目标帧率 */
  fps: number
}

/** 裁剪滤镜配置 */
export interface CropFilter {
  enabled: boolean
  /** 裁剪宽度 */
  width: number
  /** 裁剪高度 */
  height: number
  /** 起始 X 坐标 */
  x: number
  /** 起始 Y 坐标 */
  y: number
}

/** 色彩空间转换滤镜 */
export interface ColorSpaceFilter {
  enabled: boolean
  /** 目标色彩空间 */
  colorSpace?: ColorSpace
  /** 目标传递特性 */
  colorTransfer?: ColorTransfer
  /** 目标原色 */
  colorPrimaries?: ColorPrimaries
}

/** 去隔行滤镜 */
export interface DeinterlaceFilter {
  enabled: boolean
  /** 去隔行模式: yadif, bwdif */
  mode: 'yadif' | 'bwdif'
}

/** 视频滤镜配置 */
export interface VideoFilters {
  scale?: ScaleFilter
  fps?: FpsFilter
  crop?: CropFilter
  colorSpace?: ColorSpaceFilter
  deinterlace?: DeinterlaceFilter
}
