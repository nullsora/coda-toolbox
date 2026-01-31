/**
 * 额外工具 Store
 * 用于管理抽取、封装、拼接等工具的独立文件管理
 */

import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

/** 工具类型 */
export type ToolType = 'extract' | 'mux' | 'concat'

/** 轨道类型 */
export type TrackType = 'video' | 'audio' | 'subtitle'

/** 轨道信息 */
export interface TrackInfo {
  /** 轨道索引 */
  index: number
  /** 轨道类型 */
  type: TrackType
  /** 编解码器 */
  codec: string
  /** 语言 */
  language?: string
  /** 标题/备注 */
  title?: string
  /** 是否选中 */
  selected: boolean
}

/** 工具文件信息 */
export interface ToolFile {
  /** 唯一标识 */
  id: string
  /** 文件路径 */
  path: string
  /** 文件名 */
  name: string
  /** 文件大小 (字节) */
  size?: number
  /** 时长 (秒) */
  duration?: number
  /** 轨道列表 (用于抽取和封装) */
  tracks?: TrackInfo[]
  /** 排序顺序 (用于拼接) */
  order?: number
}

/** 抽取配置 */
export interface ExtractConfig {
  /** 输出目录 */
  outputDir: string
  /** 选中的轨道索引 */
  selectedTracks: number[]
  /** 是否保持原始编码 (copy) */
  copyCodec: boolean
}

/** 封装配置 */
export interface MuxConfig {
  /** 输出路径 */
  outputPath: string
  /** 输出格式 */
  format: 'mp4' | 'mkv' | 'webm' | 'mov'
  /** 是否保持原始编码 (copy) */
  copyCodec: boolean
}

/** 拼接配置 */
export interface ConcatConfig {
  /** 输出路径 */
  outputPath: string
  /** 输出格式 */
  format: 'mp4' | 'mkv' | 'webm' | 'mov'
  /** 拼接模式 */
  mode: 'demuxer' | 'filter'
  /** 是否重新编码 */
  reEncode: boolean
}

/** 生成唯一ID */
function generateId(): string {
  return Date.now().toString(36) + Math.random().toString(36).substring(2, 9)
}

/** 从路径提取文件名 */
function getFileName(path: string): string {
  return path.split(/[\\/]/).pop() || path
}

export const useToolsStore = defineStore('tools', () => {
  // ========== 抽取功能状态 ==========
  const extractFiles = ref<ToolFile[]>([])
  const extractConfig = ref<ExtractConfig>({
    outputDir: '',
    selectedTracks: [],
    copyCodec: true
  })

  // ========== 封装功能状态 ==========
  const muxFiles = ref<ToolFile[]>([])
  const muxConfig = ref<MuxConfig>({
    outputPath: '',
    format: 'mkv',
    copyCodec: true
  })

  // ========== 拼接功能状态 ==========
  const concatFiles = ref<ToolFile[]>([])
  const concatConfig = ref<ConcatConfig>({
    outputPath: '',
    format: 'mp4',
    mode: 'demuxer',
    reEncode: false
  })

  // ========== 通用 Getters ==========
  const hasExtractFiles = computed(() => extractFiles.value.length > 0)
  const hasMuxFiles = computed(() => muxFiles.value.length > 0)
  const hasConcatFiles = computed(() => concatFiles.value.length > 0)

  // ========== 抽取功能 Actions ==========
  function addExtractFile(path: string): string {
    const id = generateId()
    extractFiles.value.push({
      id,
      path,
      name: getFileName(path),
      tracks: []
    })
    return id
  }

  function removeExtractFile(id: string) {
    const index = extractFiles.value.findIndex((f) => f.id === id)
    if (index > -1) {
      extractFiles.value.splice(index, 1)
    }
  }

  function updateExtractFile(id: string, updates: Partial<ToolFile>) {
    const file = extractFiles.value.find((f) => f.id === id)
    if (file) {
      Object.assign(file, updates)
    }
  }

  function clearExtractFiles() {
    extractFiles.value = []
  }

  function setExtractConfig(config: Partial<ExtractConfig>) {
    Object.assign(extractConfig.value, config)
  }

  // ========== 封装功能 Actions ==========
  function addMuxFile(path: string, type?: TrackType): string {
    const id = generateId()
    muxFiles.value.push({
      id,
      path,
      name: getFileName(path),
      tracks: type
        ? [
            {
              index: 0,
              type,
              codec: '',
              selected: true
            }
          ]
        : []
    })
    return id
  }

  function removeMuxFile(id: string) {
    const index = muxFiles.value.findIndex((f) => f.id === id)
    if (index > -1) {
      muxFiles.value.splice(index, 1)
    }
  }

  function updateMuxFile(id: string, updates: Partial<ToolFile>) {
    const file = muxFiles.value.find((f) => f.id === id)
    if (file) {
      Object.assign(file, updates)
    }
  }

  function clearMuxFiles() {
    muxFiles.value = []
  }

  function setMuxConfig(config: Partial<MuxConfig>) {
    Object.assign(muxConfig.value, config)
  }

  // ========== 拼接功能 Actions ==========
  function addConcatFiles(paths: string[]): string[] {
    const ids: string[] = []
    const startOrder = concatFiles.value.length
    paths.forEach((path, index) => {
      const id = generateId()
      ids.push(id)
      concatFiles.value.push({
        id,
        path,
        name: getFileName(path),
        order: startOrder + index
      })
    })
    return ids
  }

  function removeConcatFile(id: string) {
    const index = concatFiles.value.findIndex((f) => f.id === id)
    if (index > -1) {
      concatFiles.value.splice(index, 1)
      // 重新排序
      concatFiles.value.forEach((f, i) => {
        f.order = i
      })
    }
  }

  function reorderConcatFiles(fromIndex: number, toIndex: number) {
    const [removed] = concatFiles.value.splice(fromIndex, 1)
    concatFiles.value.splice(toIndex, 0, removed)
    // 更新顺序
    concatFiles.value.forEach((f, i) => {
      f.order = i
    })
  }

  function clearConcatFiles() {
    concatFiles.value = []
  }

  function setConcatConfig(config: Partial<ConcatConfig>) {
    Object.assign(concatConfig.value, config)
  }

  // ========== 重置所有 ==========
  function resetAll() {
    clearExtractFiles()
    clearMuxFiles()
    clearConcatFiles()
    extractConfig.value = {
      outputDir: '',
      selectedTracks: [],
      copyCodec: true
    }
    muxConfig.value = {
      outputPath: '',
      format: 'mkv',
      copyCodec: true
    }
    concatConfig.value = {
      outputPath: '',
      format: 'mp4',
      mode: 'demuxer',
      reEncode: false
    }
  }

  return {
    // 抽取
    extractFiles,
    extractConfig,
    hasExtractFiles,
    addExtractFile,
    removeExtractFile,
    updateExtractFile,
    clearExtractFiles,
    setExtractConfig,
    // 封装
    muxFiles,
    muxConfig,
    hasMuxFiles,
    addMuxFile,
    removeMuxFile,
    updateMuxFile,
    clearMuxFiles,
    setMuxConfig,
    // 拼接
    concatFiles,
    concatConfig,
    hasConcatFiles,
    addConcatFiles,
    removeConcatFile,
    reorderConcatFiles,
    clearConcatFiles,
    setConcatConfig,
    // 通用
    resetAll
  }
})
