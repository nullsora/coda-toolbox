<script setup lang="ts">
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { useMessage } from 'naive-ui'
import {
  AddOutline,
  TrashOutline,
  FolderOpenOutline,
  MusicalNotesOutline,
  VideocamOutline,
  TextOutline
} from '@vicons/ionicons5'
import { useToolsStore, useFFmpegStore } from '@/stores'
import DropZone from '@/components/DropZone.vue'
import type { TrackInfo } from '@/stores/tools'
import type { MediaInfo } from '@/types'

const toolsStore = useToolsStore()
const ffmpegStore = useFFmpegStore()
const message = useMessage()
const dropZoneRef = ref<InstanceType<typeof DropZone> | null>(null)

const isLoading = ref(false)
const selectedFileId = ref<string | null>(null)

// 文件过滤器
const fileFilters = [
  { name: '视频文件', extensions: ['mp4', 'mkv', 'avi', 'mov', 'webm', 'ts', 'flv', 'm2ts', 'mts'] }
]

// 当前选中的文件
const selectedFile = computed(() => {
  if (!selectedFileId.value) return null
  return toolsStore.extractFiles.find((f) => f.id === selectedFileId.value) || null
})

// 处理文件添加
async function handleFilesAdded(paths: string[]) {
  for (const path of paths) {
    const id = toolsStore.addExtractFile(path)
    if (!selectedFileId.value) {
      selectedFileId.value = id
    }
    await loadTrackInfo(id, path)
  }
}

// 处理拖放错误
function handleDropError(msg: string) {
  message.error(msg)
}

// 选择文件
function handleSelectFile() {
  dropZoneRef.value?.openFilePicker()
}

// 加载轨道信息
async function loadTrackInfo(fileId: string, filePath: string) {
  if (!ffmpegStore.isReady) {
    message.warning('请先配置 FFmpeg')
    return
  }

  isLoading.value = true
  try {
    const ffprobePath =
      ffmpegStore.ffprobePath || ffmpegStore.ffmpegPath.replace('ffmpeg', 'ffprobe')
    const info = await invoke<MediaInfo>('get_media_info', {
      ffprobePath,
      filePath
    })

    // 转换为 TrackInfo
    const tracks: TrackInfo[] = []
    let index = 0

    info.videoStreams.forEach((stream) => {
      tracks.push({
        index: index++,
        type: 'video',
        codec: stream.codec,
        language: stream.language,
        title: `视频 #${tracks.filter((t) => t.type === 'video').length + 1} - ${stream.codec} ${stream.width}x${stream.height}`,
        selected: false
      })
    })

    info.audioStreams.forEach((stream) => {
      tracks.push({
        index: index++,
        type: 'audio',
        codec: stream.codec,
        language: stream.language,
        title: `音频 #${tracks.filter((t) => t.type === 'audio').length + 1} - ${stream.codec} ${stream.channels}ch`,
        selected: false
      })
    })

    info.subtitleStreams.forEach((stream) => {
      tracks.push({
        index: index++,
        type: 'subtitle',
        codec: stream.codec,
        language: stream.language,
        title: `字幕 #${tracks.filter((t) => t.type === 'subtitle').length + 1} - ${stream.codec}`,
        selected: false
      })
    })

    toolsStore.updateExtractFile(fileId, {
      tracks,
      duration: info.duration,
      size: info.fileSize
    })
  } catch (error) {
    console.error('加载轨道信息失败:', error)
    message.error(`加载轨道信息失败: ${error}`)
  } finally {
    isLoading.value = false
  }
}

// 切换轨道选择
function toggleTrack(track: TrackInfo) {
  track.selected = !track.selected
}

// 选择全部轨道
function selectAllTracks() {
  if (selectedFile.value?.tracks) {
    selectedFile.value.tracks.forEach((t) => (t.selected = true))
  }
}

// 取消全部选择
function deselectAllTracks() {
  if (selectedFile.value?.tracks) {
    selectedFile.value.tracks.forEach((t) => (t.selected = false))
  }
}

// 获取已选择的轨道数量
const selectedTracksCount = computed(() => {
  if (!selectedFile.value?.tracks) return 0
  return selectedFile.value.tracks.filter((t) => t.selected).length
})

// 选择输出目录
async function handleSelectOutputDir() {
  const result = await open({
    directory: true
  })
  if (result) {
    toolsStore.setExtractConfig({ outputDir: result })
  }
}

// 执行抽取
async function handleExtract() {
  if (!selectedFile.value) {
    message.warning('请先选择文件')
    return
  }

  const selectedTracks = selectedFile.value.tracks?.filter((t) => t.selected) || []
  if (selectedTracks.length === 0) {
    message.warning('请至少选择一个轨道')
    return
  }

  if (!toolsStore.extractConfig.outputDir) {
    message.warning('请选择输出目录')
    return
  }

  isLoading.value = true
  try {
    const trackSpecs = selectedTracks.map((track) => ({
      file_path: selectedFile.value!.path,
      track_index: track.index,
      track_type: track.type,
      output_ext: track.type === 'video' ? 'mp4' : track.type === 'audio' ? 'aac' : 'srt'
    }))

    const result = await invoke<{ success: boolean; output_paths: string[]; error?: string }>(
      'extract_tracks',
      {
        taskId: `extract-${Date.now()}`,
        ffmpegPath: ffmpegStore.ffmpegPath,
        inputPath: selectedFile.value!.path,
        tracks: trackSpecs,
        outputDir: toolsStore.extractConfig.outputDir,
        copyCodec: toolsStore.extractConfig.copyCodec
      }
    )

    if (result.success) {
      message.success(`成功抽取 ${result.output_paths.length} 个轨道`)
    } else {
      message.error(result.error || '抽取失败')
    }
  } catch (error) {
    console.error('抽取失败:', error)
    message.error(`抽取失败: ${error}`)
  } finally {
    isLoading.value = false
  }
}

// 移除文件
function removeFile(id: string) {
  toolsStore.removeExtractFile(id)
  if (selectedFileId.value === id) {
    selectedFileId.value = toolsStore.extractFiles[0]?.id || null
  }
}

// 获取轨道图标
function getTrackIcon(type: string) {
  switch (type) {
    case 'video':
      return VideocamOutline
    case 'audio':
      return MusicalNotesOutline
    case 'subtitle':
      return TextOutline
    default:
      return VideocamOutline
  }
}

// 格式化文件大小
function formatFileSize(bytes?: number): string {
  if (!bytes) return ''
  const units = ['B', 'KB', 'MB', 'GB']
  let size = bytes
  let unitIndex = 0
  while (size >= 1024 && unitIndex < units.length - 1) {
    size /= 1024
    unitIndex++
  }
  return `${size.toFixed(1)} ${units[unitIndex]}`
}

// 格式化时长
function formatDuration(seconds?: number): string {
  if (!seconds) return ''
  const h = Math.floor(seconds / 3600)
  const m = Math.floor((seconds % 3600) / 60)
  const s = Math.floor(seconds % 60)
  if (h > 0) {
    return `${h}:${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`
  }
  return `${m}:${s.toString().padStart(2, '0')}`
}
</script>

<template>
  <DropZone
    ref="dropZoneRef"
    :filters="fileFilters"
    message="拖放视频文件"
    hint="或点击添加"
    :multiple="true"
    @files-added="handleFilesAdded"
    @error="handleDropError"
  >
    <NFlex vertical style="height: 100%; gap: 16px">
      <!-- 页面标题 -->
      <NPageHeader title="视频抽取" subtitle="从视频文件中抽取音频、视频或字幕轨道" />

      <!-- 主要内容 -->
      <NFlex style="flex: 1; min-height: 0" :gap="16">
        <!-- 左侧：文件列表 -->
        <NCard title="源文件" style="width: 280px">
          <template #header-extra>
            <NButton size="small" @click="handleSelectFile">
              <template #icon>
                <NIcon><AddOutline /></NIcon>
              </template>
              添加
            </NButton>
          </template>

          <NScrollbar style="max-height: 400px">
            <NFlex
              v-if="toolsStore.extractFiles.length === 0"
              justify="center"
              style="padding: 40px 0"
            >
              <NEmpty description="拖放或点击添加文件" />
            </NFlex>

            <NList v-else hoverable clickable>
              <NListItem
                v-for="file in toolsStore.extractFiles"
                :key="file.id"
                :class="{ 'is-selected': selectedFileId === file.id }"
                @click="selectedFileId = file.id"
              >
                <NThing :title="file.name">
                  <template #description>
                    <NText depth="3" style="font-size: 12px">
                      {{ formatFileSize(file.size) }}
                      <template v-if="file.duration">
                        · {{ formatDuration(file.duration) }}
                      </template>
                    </NText>
                  </template>
                </NThing>
                <template #suffix>
                  <NButton size="tiny" quaternary circle @click.stop="removeFile(file.id)">
                    <template #icon>
                      <NIcon><TrashOutline /></NIcon>
                    </template>
                  </NButton>
                </template>
              </NListItem>
            </NList>
          </NScrollbar>
        </NCard>

        <!-- 右侧：轨道选择 -->
        <NCard title="轨道选择" style="flex: 1">
          <template #header-extra>
            <NFlex :gap="8">
              <NButton size="small" :disabled="!selectedFile" @click="selectAllTracks">
                全选
              </NButton>
              <NButton size="small" :disabled="!selectedFile" @click="deselectAllTracks">
                取消
              </NButton>
            </NFlex>
          </template>

          <NSpin :show="isLoading">
            <NScrollbar style="max-height: 300px">
              <NFlex v-if="!selectedFile" justify="center" style="padding: 60px 0">
                <NEmpty description="请先选择一个文件" />
              </NFlex>

              <NFlex
                v-else-if="!selectedFile.tracks || selectedFile.tracks.length === 0"
                justify="center"
                style="padding: 60px 0"
              >
                <NEmpty description="未检测到可用轨道" />
              </NFlex>

              <NList v-else hoverable clickable>
                <NListItem
                  v-for="track in selectedFile.tracks"
                  :key="track.index"
                  @click="toggleTrack(track)"
                >
                  <template #prefix>
                    <NCheckbox
                      :checked="track.selected"
                      @click.stop
                      @update:checked="track.selected = $event"
                    />
                  </template>
                  <NThing>
                    <template #avatar>
                      <NIcon size="20" :component="getTrackIcon(track.type)" />
                    </template>
                    <template #header>
                      {{ track.title }}
                    </template>
                    <template #description>
                      <NFlex :gap="8">
                        <NTag size="small" :bordered="false">{{ track.codec }}</NTag>
                        <NTag v-if="track.language" size="small" :bordered="false" type="info">
                          {{ track.language }}
                        </NTag>
                      </NFlex>
                    </template>
                  </NThing>
                </NListItem>
              </NList>
            </NScrollbar>
          </NSpin>
        </NCard>
      </NFlex>

      <!-- 底部：配置和操作 -->
      <NCard>
        <NFlex justify="space-between" align="center">
          <NFlex align="center" :gap="16">
            <NFlex align="center" :gap="8">
              <NText>输出目录:</NText>
              <NInput
                :value="toolsStore.extractConfig.outputDir"
                placeholder="选择输出目录"
                readonly
                style="width: 300px"
              />
              <NButton @click="handleSelectOutputDir">
                <template #icon>
                  <NIcon><FolderOpenOutline /></NIcon>
                </template>
                浏览
              </NButton>
            </NFlex>
            <NCheckbox
              :checked="toolsStore.extractConfig.copyCodec"
              @update:checked="toolsStore.setExtractConfig({ copyCodec: $event })"
            >
              保持原始编码
            </NCheckbox>
          </NFlex>

          <NButton
            type="primary"
            size="large"
            :disabled="selectedTracksCount === 0 || !toolsStore.extractConfig.outputDir"
            @click="handleExtract"
          >
            抽取选中轨道 ({{ selectedTracksCount }})
          </NButton>
        </NFlex>
      </NCard>
    </NFlex>
  </DropZone>
</template>

<style scoped>
.is-selected {
  background-color: var(--n-item-color-active);
}
</style>
