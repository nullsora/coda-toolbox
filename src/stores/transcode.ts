/**
 * 转码参数状态管理
 */

import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { writeText, readText } from '@tauri-apps/plugin-clipboard-manager'
import type { ContainerFormat, VideoFilters } from '@/types/ffmpeg'
import type { VideoEncodingOptions, AudioEncodingOptions } from '@/types/task'

/** 转码预设配置 */
export interface TranscodePreset {
  id: string
  name: string
  description?: string
  outputConfig: OutputConfig
  videoOptions: VideoEncodingOptions
  audioOptions: AudioEncodingOptions
}

/** 输出配置 */
export interface OutputConfig {
  /** 输出容器格式 */
  format: ContainerFormat
  /** 文件后缀 (如 "_converted") */
  suffix: string
  /** 输出目录 (空则同源文件目录) */
  outputDir: string
  /** 是否添加时间戳 */
  useTimestamp: boolean
}

/** 完整转码配置 */
export interface TranscodeConfig {
  outputConfig: OutputConfig
  videoOptions: VideoEncodingOptions
  audioOptions: AudioEncodingOptions
}

/** 创建默认视频滤镜配置 */
function createDefaultFilters(): VideoFilters {
  return {
    scale: {
      enabled: false,
      width: 1920,
      height: -1,
      algorithm: 'lanczos',
      keepAspectRatio: true
    },
    fps: {
      enabled: false,
      fps: 30
    },
    crop: {
      enabled: false,
      width: 1920,
      height: 1080,
      x: 0,
      y: 0
    },
    colorSpace: {
      enabled: false,
      colorSpace: 'bt709',
      colorTransfer: 'bt709',
      colorPrimaries: 'bt709'
    },
    deinterlace: {
      enabled: false,
      mode: 'yadif'
    }
  }
}

/** 创建默认输出配置 */
function createDefaultOutputConfig(): OutputConfig {
  return {
    format: 'mp4',
    suffix: '',
    outputDir: '',
    useTimestamp: true
  }
}

/** 创建默认视频编码选项 */
function createDefaultVideoOptions(): VideoEncodingOptions {
  return {
    encoder: 'libx264',
    preset: 'medium',
    rateControl: 'crf',
    crf: 23,
    bitrate: 5000,
    maxBitrate: 8000,
    bufferSize: 10000,
    pixelFormat: 'yuv420p',
    filters: createDefaultFilters()
  }
}

/** 创建默认响度均衡配置 */
function createDefaultLoudnormConfig() {
  return {
    enabled: false,
    targetLufs: -14,
    loudnessRange: 7,
    truePeak: -2
  }
}

/** 创建默认音频编码选项 */
function createDefaultAudioOptions(): AudioEncodingOptions {
  return {
    encoder: 'aac',
    bitrate: 128,
    sampleRate: 48000,
    channels: 2,
    loudnorm: createDefaultLoudnormConfig()
  }
}

export const useTranscodeStore = defineStore('transcode', () => {
  // 输出配置
  const outputConfig = ref<OutputConfig>(createDefaultOutputConfig())

  // 视频编码选项
  const videoOptions = ref<VideoEncodingOptions>(createDefaultVideoOptions())

  // 音频编码选项
  const audioOptions = ref<AudioEncodingOptions>(createDefaultAudioOptions())

  // 保存的预设列表
  const presets = ref<TranscodePreset[]>([])

  // 计算属性
  const isVideoCopy = computed(() => videoOptions.value.encoder === 'copy')
  const isAudioCopy = computed(() => audioOptions.value.encoder === 'copy')
  const showBitrateOptions = computed(
    () => videoOptions.value.rateControl === 'cbr' || videoOptions.value.rateControl === 'vbr'
  )

  /** 生成输出文件路径 */
  function generateOutputPath(inputPath: string): string {
    const lastDot = inputPath.lastIndexOf('.')
    const lastSlash = Math.max(inputPath.lastIndexOf('/'), inputPath.lastIndexOf('\\'))
    const baseName = lastDot > lastSlash ? inputPath.substring(0, lastDot) : inputPath
    const dir = lastSlash > -1 ? inputPath.substring(0, lastSlash + 1) : ''
    const fileName = lastSlash > -1 ? baseName.substring(lastSlash + 1) : baseName
    
    const outputDir = outputConfig.value.outputDir || dir
    const suffix = outputConfig.value.suffix || ''
    const timestamp = outputConfig.value.useTimestamp ? `_${Date.now()}` : ''
    const ext = outputConfig.value.format
    
    return `${outputDir}${fileName}${suffix}${timestamp}.${ext}`
  }

  /** 获取当前完整配置 */
  function getConfig(): TranscodeConfig {
    return {
      outputConfig: JSON.parse(JSON.stringify(outputConfig.value)),
      videoOptions: JSON.parse(JSON.stringify(videoOptions.value)),
      audioOptions: JSON.parse(JSON.stringify(audioOptions.value))
    }
  }

  /** 应用配置 */
  function applyConfig(config: TranscodeConfig) {
    outputConfig.value = JSON.parse(JSON.stringify(config.outputConfig))
    videoOptions.value = JSON.parse(JSON.stringify(config.videoOptions))
    audioOptions.value = JSON.parse(JSON.stringify(config.audioOptions))
  }

  /** 重置为默认配置 */
  function resetToDefault() {
    outputConfig.value = createDefaultOutputConfig()
    videoOptions.value = createDefaultVideoOptions()
    audioOptions.value = createDefaultAudioOptions()
  }

  // ============================================================================
  // 预设管理（持久化）
  // ============================================================================

  /** 从后端加载所有预设 */
  async function loadPresets() {
    try {
      const loadedPresets = await invoke<TranscodePreset[]>('get_presets')
      presets.value = loadedPresets
    } catch (error) {
      console.error('加载预设失败:', error)
    }
  }

  /** 保存当前配置为预设 */
  async function saveAsPreset(name: string, description?: string): Promise<TranscodePreset> {
    const preset: TranscodePreset = {
      id: Date.now().toString(),
      name,
      description,
      ...getConfig()
    }
    
    try {
      await invoke('save_preset', { preset })
      presets.value.push(preset)
    } catch (error) {
      console.error('保存预设失败:', error)
      throw error
    }
    
    return preset
  }

  /** 加载预设到当前配置 */
  function applyPreset(presetId: string) {
    const preset = presets.value.find((p) => p.id === presetId)
    if (preset) {
      applyConfig({
        outputConfig: preset.outputConfig,
        videoOptions: preset.videoOptions,
        audioOptions: preset.audioOptions
      })
    }
  }

  /** 删除预设 */
  async function deletePreset(presetId: string) {
    try {
      await invoke('delete_preset', { presetId })
      const index = presets.value.findIndex((p) => p.id === presetId)
      if (index !== -1) {
        presets.value.splice(index, 1)
      }
    } catch (error) {
      console.error('删除预设失败:', error)
      throw error
    }
  }

  /** 导出预设为 JSON（复制到剪贴板） */
  async function exportPreset(presetId: string): Promise<string> {
    try {
      const json = await invoke<string>('export_preset', { presetId })
      await writeText(json)
      return json
    } catch (error) {
      console.error('导出预设失败:', error)
      throw error
    }
  }

  /** 从剪贴板导入预设 */
  async function importPresetFromClipboard(): Promise<TranscodePreset> {
    try {
      const json = await readText()
      if (!json) {
        throw new Error('剪贴板为空')
      }
      const preset = await invoke<TranscodePreset>('import_preset', { jsonContent: json })
      presets.value.push(preset)
      return preset
    } catch (error) {
      console.error('导入预设失败:', error)
      throw error
    }
  }

  /** 打开预设存储目录 */
  async function openPresetsFolder(): Promise<string> {
    try {
      const path = await invoke<string>('open_presets_folder')
      const { revealItemInDir } = await import('@tauri-apps/plugin-opener')
      await revealItemInDir(path)
      return path
    } catch (error) {
      console.error('打开预设目录失败:', error)
      throw error
    }
  }

  return {
    // 状态
    outputConfig,
    videoOptions,
    audioOptions,
    presets,

    // 计算属性
    isVideoCopy,
    isAudioCopy,
    showBitrateOptions,

    // 方法
    generateOutputPath,
    getConfig,
    applyConfig,
    resetToDefault,
    
    // 预设管理
    loadPresets,
    saveAsPreset,
    applyPreset,
    deletePreset,
    exportPreset,
    importPresetFromClipboard,
    openPresetsFolder
  }
})
