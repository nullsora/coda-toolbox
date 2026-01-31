/**
 * 媒体信息类型定义
 */

/** 视频流信息 */
export interface VideoStreamInfo {
  index: number
  codec: string
  codecLongName: string
  profile?: string
  width: number
  height: number
  displayAspectRatio: string
  pixelFormat: string
  frameRate: number
  bitrate?: number
  duration: number
  language?: string
  title?: string
}

/** 音频流信息 */
export interface AudioStreamInfo {
  index: number
  codec: string
  codecLongName: string
  sampleRate: number
  channels: number
  channelLayout: string
  bitrate?: number
  duration: number
  language?: string
  title?: string
}

/** 字幕流信息 */
export interface SubtitleStreamInfo {
  index: number
  codec: string
  language?: string
  title?: string
}

/** 媒体文件信息 */
export interface MediaInfo {
  /** 文件路径 */
  filePath: string
  /** 文件名 */
  fileName: string
  /** 文件大小 (字节) */
  fileSize: number
  /** 容器格式 */
  format: string
  /** 格式长名称 */
  formatLongName: string
  /** 总时长 (秒) */
  duration: number
  /** 总码率 (bps) */
  bitrate: number
  /** 视频流列表 */
  videoStreams: VideoStreamInfo[]
  /** 音频流列表 */
  audioStreams: AudioStreamInfo[]
  /** 字幕流列表 */
  subtitleStreams: SubtitleStreamInfo[]
  /** 元数据 */
  metadata: Record<string, string>
}
