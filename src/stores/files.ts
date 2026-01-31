/**
 * 文件选择 Store
 */

import { defineStore } from 'pinia'
import { ref, computed } from 'vue'

/** 文件类型 */
export type FileType = 'video' | 'audio' | 'image' | 'unknown'

/** 选择的文件信息 */
export interface SelectedFile {
  /** 文件路径 */
  path: string
  /** 文件名 */
  name: string
  /** 文件大小 (字节) */
  size?: number
  /** 文件类型 */
  type: FileType
}

/** 根据扩展名判断文件类型 */
function getFileType(path: string): FileType {
  const ext = path.split('.').pop()?.toLowerCase() || ''
  const videoExts = ['mp4', 'mkv', 'avi', 'mov', 'wmv', 'flv', 'webm', 'm4v', 'ts', 'mts', 'm2ts']
  const audioExts = ['mp3', 'wav', 'flac', 'aac', 'ogg', 'm4a', 'wma']
  const imageExts = ['jpg', 'jpeg', 'png', 'gif', 'bmp', 'webp', 'tiff']

  if (videoExts.includes(ext)) return 'video'
  if (audioExts.includes(ext)) return 'audio'
  if (imageExts.includes(ext)) return 'image'
  return 'unknown'
}

/** 从路径提取文件名 */
function getFileName(path: string): string {
  return path.split(/[\\/]/).pop() || path
}

export const useFilesStore = defineStore('files', () => {
  // State
  const selectedFiles = ref<SelectedFile[]>([])
  const currentFileType = ref<FileType | null>(null)

  // Getters
  const hasFiles = computed(() => selectedFiles.value.length > 0)
  const fileCount = computed(() => selectedFiles.value.length)
  const firstFile = computed(() => selectedFiles.value[0] || null)

  // Actions
  function addFiles(paths: string[]) {
    if (paths.length === 0) return false

    const newFiles: SelectedFile[] = paths.map((path) => ({
      path,
      name: getFileName(path),
      type: getFileType(path)
    }))

    // 检查类型是否一致
    const firstType = newFiles[0].type
    const allSameType = newFiles.every((f) => f.type === firstType)

    if (!allSameType) {
      return false // 类型不一致，拒绝添加
    }

    // 如果已有文件，检查与已有文件类型是否一致
    if (currentFileType.value && currentFileType.value !== firstType) {
      return false // 与已有文件类型不一致
    }

    // 过滤重复文件
    const existingPaths = new Set(selectedFiles.value.map((f) => f.path))
    const uniqueNewFiles = newFiles.filter((f) => !existingPaths.has(f.path))

    if (uniqueNewFiles.length === 0) return true // 都是重复的，但不算错误

    selectedFiles.value.push(...uniqueNewFiles)
    currentFileType.value = firstType

    return true
  }

  function removeFile(path: string) {
    const index = selectedFiles.value.findIndex((f) => f.path === path)
    if (index > -1) {
      selectedFiles.value.splice(index, 1)
    }
    if (selectedFiles.value.length === 0) {
      currentFileType.value = null
    }
  }

  function clearFiles() {
    selectedFiles.value = []
    currentFileType.value = null
  }

  function setFiles(paths: string[]) {
    clearFiles()
    return addFiles(paths)
  }

  return {
    // State
    selectedFiles,
    currentFileType,
    // Getters
    hasFiles,
    fileCount,
    firstFile,
    // Actions
    addFiles,
    removeFile,
    clearFiles,
    setFiles
  }
})
