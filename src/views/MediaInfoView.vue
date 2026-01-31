<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useMessage } from 'naive-ui'
import { useFilesStore, useFFmpegStore } from '@/stores'
import type { MediaInfo } from '@/types/media'
import { RefreshOutline } from '@vicons/ionicons5'

const filesStore = useFilesStore()
const ffmpegStore = useFFmpegStore()
const message = useMessage()

// 当前选中的文件路径
const selectedFilePath = ref<string | null>(null)

// 媒体信息
const mediaInfo = ref<MediaInfo | null>(null)
const isLoading = ref(false)

// 文件选择选项
const fileOptions = computed(() =>
  filesStore.selectedFiles.map((file) => ({
    label: file.name,
    value: file.path
  }))
)

// 格式化文件大小
function formatFileSize(bytes: number): string {
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  let size = bytes
  let unitIndex = 0
  while (size >= 1024 && unitIndex < units.length - 1) {
    size /= 1024
    unitIndex++
  }
  return `${size.toFixed(2)} ${units[unitIndex]}`
}

// 格式化时长
function formatDuration(seconds: number): string {
  const hours = Math.floor(seconds / 3600)
  const minutes = Math.floor((seconds % 3600) / 60)
  const secs = Math.floor(seconds % 60)
  const ms = Math.round((seconds % 1) * 1000)

  if (hours > 0) {
    return `${hours}:${minutes.toString().padStart(2, '0')}:${secs.toString().padStart(2, '0')}.${ms.toString().padStart(3, '0')}`
  }
  return `${minutes}:${secs.toString().padStart(2, '0')}.${ms.toString().padStart(3, '0')}`
}

// 格式化码率
function formatBitrate(bps: number | undefined): string {
  if (!bps) return 'N/A'
  if (bps >= 1000000) {
    return `${(bps / 1000000).toFixed(2)} Mbps`
  }
  return `${(bps / 1000).toFixed(0)} Kbps`
}

// 加载媒体信息
async function loadMediaInfo() {
  if (!selectedFilePath.value) return

  if (!ffmpegStore.isReady) {
    message.warning('请先配置 FFmpeg 路径')
    return
  }

  isLoading.value = true
  try {
    // 优先使用检测到的 ffprobe 路径，否则从 ffmpeg 路径推断
    let ffprobePath = ffmpegStore.ffprobePath
    if (!ffprobePath) {
      // 尝试从 ffmpeg 路径推断
      ffprobePath = ffmpegStore.ffmpegPath.replace(/ffmpeg(\.exe)?$/i, (match) => {
        return match.toLowerCase().includes('.exe') ? 'ffprobe.exe' : 'ffprobe'
      })
      console.warn('[MediaInfoView] ffprobePath 未设置，从 ffmpegPath 推断:', ffprobePath)
    }
    console.log('[MediaInfoView] 使用 ffprobe 路径:', ffprobePath)

    const info = await invoke<MediaInfo>('get_media_info', {
      ffprobePath,
      filePath: selectedFilePath.value
    })
    mediaInfo.value = info
  } catch (error) {
    console.error('获取媒体信息失败:', error)
    message.error(`获取媒体信息失败: ${error}`)
    mediaInfo.value = null
  } finally {
    isLoading.value = false
  }
}

// 当选择的文件变化时自动加载信息
watch(selectedFilePath, (newPath) => {
  if (newPath) {
    loadMediaInfo()
  } else {
    mediaInfo.value = null
  }
})

// 当文件列表变化时，自动选择第一个
watch(
  () => filesStore.selectedFiles,
  (files) => {
    if (files.length > 0 && !selectedFilePath.value) {
      selectedFilePath.value = files[0].path
    } else if (files.length === 0) {
      selectedFilePath.value = null
      mediaInfo.value = null
    }
  },
  { immediate: true }
)
</script>

<template>
  <div class="media-info-view">
    <!-- 文件选择器 -->
    <NCard size="small" class="file-selector">
      <NFlex align="center" :gap="12">
        <NText>选择文件:</NText>
        <NSelect
          v-model:value="selectedFilePath"
          :options="fileOptions"
          placeholder="请先在文件选择页面添加文件"
          style="flex: 1"
          :disabled="filesStore.selectedFiles.length === 0"
        />
        <NButton :disabled="!selectedFilePath" :loading="isLoading" @click="loadMediaInfo">
          <template #icon>
            <NIcon><RefreshOutline /></NIcon>
          </template>
          刷新
        </NButton>
      </NFlex>
    </NCard>

    <!-- 空状态 -->
    <NEmpty v-if="!selectedFilePath" description="请先在文件选择页面添加文件" class="empty-state" />

    <!-- 加载中 -->
    <NSpin v-else-if="isLoading" class="loading-state">
      <template #description>正在获取媒体信息...</template>
    </NSpin>

    <!-- 媒体信息展示 -->
    <NScrollbar v-else-if="mediaInfo" class="info-scroll">
      <NFlex vertical :gap="12">
        <!-- 基本信息 -->
        <NCard title="基本信息" size="small">
          <NDescriptions :column="2" label-placement="left" bordered>
            <NDescriptionsItem label="文件名">
              {{ mediaInfo.fileName }}
            </NDescriptionsItem>
            <NDescriptionsItem label="文件大小">
              {{ formatFileSize(mediaInfo.fileSize) }}
            </NDescriptionsItem>
            <NDescriptionsItem label="容器格式">
              {{ mediaInfo.format }}
            </NDescriptionsItem>
            <NDescriptionsItem label="格式名称">
              {{ mediaInfo.formatLongName }}
            </NDescriptionsItem>
            <NDescriptionsItem label="总时长">
              {{ formatDuration(mediaInfo.duration) }}
            </NDescriptionsItem>
            <NDescriptionsItem label="总码率">
              {{ formatBitrate(mediaInfo.bitrate) }}
            </NDescriptionsItem>
          </NDescriptions>
        </NCard>

        <!-- 视频流 -->
        <NCard v-if="mediaInfo.videoStreams.length > 0" title="视频流" size="small">
          <NCollapse>
            <NCollapseItem
              v-for="stream in mediaInfo.videoStreams"
              :key="stream.index"
              :title="`视频流 #${stream.index}: ${stream.codec.toUpperCase()}`"
              :name="stream.index"
            >
              <NDescriptions :column="2" label-placement="left" bordered size="small">
                <NDescriptionsItem label="编码器">
                  {{ stream.codecLongName }}
                </NDescriptionsItem>
                <NDescriptionsItem label="配置文件">
                  {{ stream.profile || 'N/A' }}
                </NDescriptionsItem>
                <NDescriptionsItem label="分辨率">
                  {{ stream.width }} × {{ stream.height }}
                </NDescriptionsItem>
                <NDescriptionsItem label="宽高比">
                  {{ stream.displayAspectRatio }}
                </NDescriptionsItem>
                <NDescriptionsItem label="像素格式">
                  {{ stream.pixelFormat }}
                </NDescriptionsItem>
                <NDescriptionsItem label="帧率">
                  {{ stream.frameRate.toFixed(3) }} fps
                </NDescriptionsItem>
                <NDescriptionsItem label="码率">
                  {{ formatBitrate(stream.bitrate) }}
                </NDescriptionsItem>
                <NDescriptionsItem label="时长">
                  {{ formatDuration(stream.duration) }}
                </NDescriptionsItem>
              </NDescriptions>
            </NCollapseItem>
          </NCollapse>
        </NCard>

        <!-- 音频流 -->
        <NCard v-if="mediaInfo.audioStreams.length > 0" title="音频流" size="small">
          <NCollapse>
            <NCollapseItem
              v-for="stream in mediaInfo.audioStreams"
              :key="stream.index"
              :title="`音频流 #${stream.index}: ${stream.codec.toUpperCase()}`"
              :name="stream.index"
            >
              <NDescriptions :column="2" label-placement="left" bordered size="small">
                <NDescriptionsItem label="编码器">
                  {{ stream.codecLongName }}
                </NDescriptionsItem>
                <NDescriptionsItem label="采样率"> {{ stream.sampleRate }} Hz </NDescriptionsItem>
                <NDescriptionsItem label="声道数">
                  {{ stream.channels }}
                </NDescriptionsItem>
                <NDescriptionsItem label="声道布局">
                  {{ stream.channelLayout || 'N/A' }}
                </NDescriptionsItem>
                <NDescriptionsItem label="码率">
                  {{ formatBitrate(stream.bitrate) }}
                </NDescriptionsItem>
                <NDescriptionsItem label="时长">
                  {{ formatDuration(stream.duration) }}
                </NDescriptionsItem>
              </NDescriptions>
            </NCollapseItem>
          </NCollapse>
        </NCard>

        <!-- 字幕流 -->
        <NCard v-if="mediaInfo.subtitleStreams.length > 0" title="字幕流" size="small">
          <NCollapse>
            <NCollapseItem
              v-for="stream in mediaInfo.subtitleStreams"
              :key="stream.index"
              :title="`字幕流 #${stream.index}: ${stream.codec.toUpperCase()}`"
              :name="stream.index"
            >
              <NDescriptions :column="2" label-placement="left" bordered size="small">
                <NDescriptionsItem label="编码格式">
                  {{ stream.codec }}
                </NDescriptionsItem>
                <NDescriptionsItem label="语言">
                  {{ stream.language || 'N/A' }}
                </NDescriptionsItem>
                <NDescriptionsItem label="标题">
                  {{ stream.title || 'N/A' }}
                </NDescriptionsItem>
              </NDescriptions>
            </NCollapseItem>
          </NCollapse>
        </NCard>

        <!-- 元数据 -->
        <NCard
          v-if="mediaInfo.metadata && Object.keys(mediaInfo.metadata).length > 0"
          title="元数据"
          size="small"
        >
          <NDescriptions :column="2" label-placement="left" bordered size="small">
            <NDescriptionsItem v-for="(value, key) in mediaInfo.metadata" :key="key" :label="key">
              {{ value }}
            </NDescriptionsItem>
          </NDescriptions>
        </NCard>
      </NFlex>
    </NScrollbar>
  </div>
</template>

<style scoped>
.media-info-view {
  display: flex;
  flex-direction: column;
  gap: 12px;
  height: 100%;
}

.file-selector {
  flex-shrink: 0;
}

.empty-state {
  margin-top: 60px;
}

.loading-state {
  display: flex;
  justify-content: center;
  align-items: center;
  flex: 1;
}

.info-scroll {
  flex: 1;
  overflow: auto;
}
</style>
