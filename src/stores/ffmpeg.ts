/**
 * FFmpeg 状态 Store
 */

import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { FFmpegDetectionResult } from '@/types'

export const useFFmpegStore = defineStore('ffmpeg', () => {
  // State
  const isDetecting = ref(false)
  const ffmpegPath = ref('')
  const ffprobePath = ref('')
  const ffmpegVersion = ref('')
  const isValid = ref(false)
  const lastError = ref<string | null>(null)

  // Getters
  const status = computed(() => {
    if (isDetecting.value) return 'detecting'
    if (isValid.value) return 'ready'
    if (lastError.value) return 'error'
    return 'unknown'
  })

  const statusText = computed(() => {
    switch (status.value) {
      case 'detecting':
        return '正在检测 FFmpeg...'
      case 'ready':
        return `FFmpeg ${ffmpegVersion.value} 已就绪`
      case 'error':
        return lastError.value || 'FFmpeg 不可用'
      default:
        return '未检测到 FFmpeg'
    }
  })

  /** 是否就绪可用 */
  const isReady = computed(() => isValid.value && ffmpegPath.value !== '')

  /** 获取 FFmpeg 配置对象 */
  const config = computed(() => ({
    ffmpegPath: ffmpegPath.value,
    ffprobePath: ffprobePath.value,
    version: ffmpegVersion.value,
    isValid: isValid.value
  }))

  // Actions
  async function detectSystemFFmpeg(): Promise<FFmpegDetectionResult> {
    isDetecting.value = true
    lastError.value = null

    try {
      const result = await invoke<FFmpegDetectionResult>('detect_system_ffmpeg')
      if (result.found) {
        ffmpegPath.value = result.path || ''
        ffprobePath.value = result.ffprobePath || ''
        ffmpegVersion.value = result.version || ''
        isValid.value = true
      } else {
        isValid.value = false
        lastError.value = result.error || '未找到 FFmpeg'
      }
      return result
    } catch (error) {
      const errorMsg = error instanceof Error ? error.message : String(error)
      isValid.value = false
      lastError.value = errorMsg
      return { found: false, error: errorMsg }
    } finally {
      isDetecting.value = false
    }
  }

  async function setCustomPath(ffmpeg: string, ffprobe: string): Promise<boolean> {
    isDetecting.value = true
    lastError.value = null

    try {
      const result = await invoke<FFmpegDetectionResult>('validate_ffmpeg_path', {
        ffmpegPath: ffmpeg,
        ffprobePath: ffprobe
      })

      if (result.found) {
        ffmpegPath.value = ffmpeg
        ffprobePath.value = ffprobe
        ffmpegVersion.value = result.version || ''
        isValid.value = true
        return true
      }

      isValid.value = false
      lastError.value = result.error || '无效的 FFmpeg 路径'
      return false
    } catch (error) {
      const errorMsg = error instanceof Error ? error.message : String(error)
      isValid.value = false
      lastError.value = errorMsg
      return false
    } finally {
      isDetecting.value = false
    }
  }

  function reset() {
    ffmpegPath.value = ''
    ffprobePath.value = ''
    ffmpegVersion.value = ''
    isValid.value = false
    lastError.value = null
  }

  return {
    // State
    isDetecting,
    ffmpegPath,
    ffprobePath,
    ffmpegVersion,
    isValid,
    lastError,
    // Getters
    status,
    statusText,
    isReady,
    config,
    // Actions
    detectSystemFFmpeg,
    setCustomPath,
    reset
  }
})
