/**
 * 应用设置 Store
 */

import { defineStore } from 'pinia'
import { ref, computed, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { AppSettings, ThemeMode, Language } from '@/types'

/** 默认设置 */
const defaultSettings: AppSettings = {
  ffmpeg: {
    ffmpegPath: '',
    ffprobePath: '',
    useSystemPath: true,
    isValid: false
  },
  queue: {
    maxConcurrent: 1,
    autoStart: true,
    autoRetry: false,
    maxRetries: 2
  },
  ui: {
    theme: 'system',
    language: 'zh-CN',
    showTaskDetails: true,
    showConsole: false
  },
  output: {
    defaultOutputDir: '',
    namingPattern: '{name}_output',
    existingFileAction: 'rename',
    deleteSourceOnComplete: false
  }
}

export const useSettingsStore = defineStore('settings', () => {
  // State
  const settings = ref<AppSettings>({ ...defaultSettings })
  const isLoading = ref(false)
  const isInitialized = ref(false)

  // Getters
  const theme = computed(() => settings.value.ui.theme)
  const language = computed(() => settings.value.ui.language)
  const ffmpegConfig = computed(() => settings.value.ffmpeg)
  const queueConfig = computed(() => settings.value.queue)
  const outputSettings = computed(() => settings.value.output)

  // 监听设置变化，自动保存
  watch(
    settings,
    async () => {
      if (isInitialized.value) {
        await saveSettings()
      }
    },
    { deep: true }
  )

  // Actions
  function setTheme(mode: ThemeMode) {
    settings.value.ui.theme = mode
  }

  function setLanguage(lang: Language) {
    settings.value.ui.language = lang
  }

  function updateFFmpegConfig(config: Partial<AppSettings['ffmpeg']>) {
    settings.value.ffmpeg = { ...settings.value.ffmpeg, ...config }
  }

  function updateQueueConfig(config: Partial<AppSettings['queue']>) {
    settings.value.queue = { ...settings.value.queue, ...config }
  }

  function updateOutputSettings(config: Partial<AppSettings['output']>) {
    settings.value.output = { ...settings.value.output, ...config }
  }

  async function loadSettings() {
    isLoading.value = true
    try {
      const saved = await invoke<AppSettings | null>('load_settings')
      if (saved) {
        // 合并加载的设置与默认设置，确保新增字段有默认值
        settings.value = {
          ffmpeg: { ...defaultSettings.ffmpeg, ...saved.ffmpeg },
          queue: { ...defaultSettings.queue, ...saved.queue },
          ui: { ...defaultSettings.ui, ...saved.ui },
          output: { ...defaultSettings.output, ...saved.output }
        }
      }
      isInitialized.value = true
    } catch (error) {
      console.error('Failed to load settings:', error)
      isInitialized.value = true
    } finally {
      isLoading.value = false
    }
  }

  async function saveSettings() {
    try {
      await invoke('save_settings', { settings: settings.value })
    } catch (error) {
      console.error('Failed to save settings:', error)
    }
  }

  function resetSettings() {
    settings.value = { ...defaultSettings }
  }

  return {
    // State
    settings,
    isLoading,
    isInitialized,
    // Getters
    theme,
    language,
    ffmpegConfig,
    queueConfig,
    outputSettings,
    // Actions
    setTheme,
    setLanguage,
    updateFFmpegConfig,
    updateQueueConfig,
    updateOutputSettings,
    loadSettings,
    saveSettings,
    resetSettings
  }
})
