/**
 * 应用更新 Store
 */

import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { check, type Update } from '@tauri-apps/plugin-updater'

export type UpdateStatus = 'idle' | 'checking' | 'available' | 'downloading' | 'ready' | 'error'

export const useUpdaterStore = defineStore('updater', () => {
  // State
  const status = ref<UpdateStatus>('idle')
  const currentUpdate = ref<Update | null>(null)
  const downloadProgress = ref(0)
  const error = ref<string | null>(null)
  const lastChecked = ref<number | null>(null)

  // Getters
  const hasUpdate = computed(() => status.value === 'available' || status.value === 'ready')
  const isChecking = computed(() => status.value === 'checking')
  const isDownloading = computed(() => status.value === 'downloading')
  const updateVersion = computed(() => currentUpdate.value?.version || null)
  const updateNotes = computed(() => currentUpdate.value?.body || null)

  // Actions
  async function checkForUpdates(silent = false): Promise<boolean> {
    if (status.value === 'checking' || status.value === 'downloading') {
      return false
    }

    status.value = 'checking'
    error.value = null

    try {
      const update = await check()
      lastChecked.value = Date.now()

      if (update) {
        currentUpdate.value = update
        status.value = 'available'
        return true
      } else {
        status.value = 'idle'
        return false
      }
    } catch (e) {
      const errorMsg = e instanceof Error ? e.message : String(e)
      error.value = errorMsg
      status.value = 'error'
      if (!silent) {
        console.error('检查更新失败:', errorMsg)
      }
      return false
    }
  }

  async function downloadAndInstall(): Promise<void> {
    if (!currentUpdate.value) {
      throw new Error('没有可用的更新')
    }

    status.value = 'downloading'
    downloadProgress.value = 0
    let totalLength = 0
    let downloadedLength = 0

    try {
      await currentUpdate.value.downloadAndInstall((event) => {
        switch (event.event) {
          case 'Started':
            downloadProgress.value = 0
            totalLength = (event.data as { contentLength?: number }).contentLength || 0
            downloadedLength = 0
            break
          case 'Progress':
            downloadedLength += event.data.chunkLength
            if (totalLength > 0) {
              downloadProgress.value = Math.round((downloadedLength / totalLength) * 100)
            }
            break
          case 'Finished':
            downloadProgress.value = 100
            status.value = 'ready'
            break
        }
      })
    } catch (e) {
      const errorMsg = e instanceof Error ? e.message : String(e)
      error.value = errorMsg
      status.value = 'error'
      throw e
    }
  }

  function reset() {
    status.value = 'idle'
    currentUpdate.value = null
    downloadProgress.value = 0
    error.value = null
  }

  return {
    // State
    status,
    currentUpdate,
    downloadProgress,
    error,
    lastChecked,

    // Getters
    hasUpdate,
    isChecking,
    isDownloading,
    updateVersion,
    updateNotes,

    // Actions
    checkForUpdates,
    downloadAndInstall,
    reset
  }
})
