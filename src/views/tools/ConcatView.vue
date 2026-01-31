<script setup lang="ts">
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { save } from '@tauri-apps/plugin-dialog'
import { useMessage } from 'naive-ui'
import {
  AddOutline,
  TrashOutline,
  ArrowUpOutline,
  ArrowDownOutline,
  ReorderFourOutline
} from '@vicons/ionicons5'
import { useToolsStore, useFFmpegStore } from '@/stores'
import DropZone from '@/components/DropZone.vue'

const toolsStore = useToolsStore()
const ffmpegStore = useFFmpegStore()
const message = useMessage()
const dropZoneRef = ref<InstanceType<typeof DropZone> | null>(null)
const isLoading = ref(false)

// 文件过滤器
const fileFilters = [
  { name: '视频文件', extensions: ['mp4', 'mkv', 'avi', 'mov', 'webm', 'ts', 'flv', 'm2ts', 'mts'] }
]

// 格式选项
const formatOptions = [
  { label: 'MP4', value: 'mp4' },
  { label: 'MKV (Matroska)', value: 'mkv' },
  { label: 'WebM', value: 'webm' },
  { label: 'MOV', value: 'mov' }
]

// 拼接模式选项
const modeOptions = [
  { label: 'Demuxer (快速，需相同编码)', value: 'demuxer' },
  { label: 'Filter (通用，可处理不同编码)', value: 'filter' }
]

// 处理文件添加
function handleFilesAdded(paths: string[]) {
  toolsStore.addConcatFiles(paths)
}

// 处理拖放错误
function handleDropError(msg: string) {
  message.error(msg)
}

// 选择文件
function handleSelectFiles() {
  dropZoneRef.value?.openFilePicker()
}

// 移除文件
function removeFile(id: string) {
  toolsStore.removeConcatFile(id)
}

// 移动文件顺序
function moveFile(index: number, direction: 'up' | 'down') {
  const newIndex = direction === 'up' ? index - 1 : index + 1
  if (newIndex < 0 || newIndex >= toolsStore.concatFiles.length) return
  toolsStore.reorderConcatFiles(index, newIndex)
}

// 选择输出路径
async function handleSelectOutput() {
  const result = await save({
    filters: [{ name: '视频文件', extensions: [toolsStore.concatConfig.format] }],
    defaultPath: `concat_output.${toolsStore.concatConfig.format}`
  })
  if (result) {
    toolsStore.setConcatConfig({ outputPath: result })
  }
}

// 执行拼接
async function handleConcat() {
  if (toolsStore.concatFiles.length < 2) {
    message.warning('请至少添加两个视频文件')
    return
  }

  if (!toolsStore.concatConfig.outputPath) {
    message.warning('请选择输出路径')
    return
  }

  if (!ffmpegStore.isReady) {
    message.warning('请先配置 FFmpeg')
    return
  }

  isLoading.value = true
  try {
    const inputPaths = toolsStore.concatFiles.map((f) => f.path)
    const useFilter = toolsStore.concatConfig.mode === 'filter'

    const result = await invoke<{
      success: boolean
      output_path?: string
      output_size?: number
      error?: string
    }>('concat_videos', {
      taskId: `concat-${Date.now()}`,
      ffmpegPath: ffmpegStore.ffmpegPath,
      inputPaths,
      outputPath: toolsStore.concatConfig.outputPath,
      useFilter
    })

    if (result.success) {
      message.success('拼接完成')
    } else {
      message.error(result.error || '拼接失败')
    }
  } catch (error) {
    console.error('拼接失败:', error)
    message.error(`拼接失败: ${error}`)
  } finally {
    isLoading.value = false
  }
}

// 计算总时长
const totalDuration = computed(() => {
  return toolsStore.concatFiles.reduce((sum, file) => sum + (file.duration || 0), 0)
})

// 格式化时长
function formatDuration(seconds?: number): string {
  if (!seconds) return '未知'
  const h = Math.floor(seconds / 3600)
  const m = Math.floor((seconds % 3600) / 60)
  const s = Math.floor(seconds % 60)
  if (h > 0) {
    return `${h}:${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`
  }
  return `${m}:${s.toString().padStart(2, '0')}`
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
      <NPageHeader title="视频拼接" subtitle="将多个视频文件拼接成一个">
        <template #extra>
          <NFlex :gap="24">
            <NStatistic label="文件数量" :value="toolsStore.concatFiles.length" />
            <NStatistic label="预计时长">
              {{ formatDuration(totalDuration) }}
            </NStatistic>
          </NFlex>
        </template>
      </NPageHeader>

      <!-- 文件列表 -->
      <NCard style="flex: 1; min-height: 0">
        <template #header>
          <NFlex align="center" :gap="8">
            <NIcon><ReorderFourOutline /></NIcon>
            <span>文件列表（拖动或使用箭头调整顺序）</span>
          </NFlex>
        </template>
        <template #header-extra>
          <NFlex :gap="8">
            <NButton @click="handleSelectFiles">
              <template #icon>
                <NIcon><AddOutline /></NIcon>
              </template>
              添加文件
            </NButton>
            <NButton
              :disabled="toolsStore.concatFiles.length === 0"
              @click="toolsStore.clearConcatFiles"
            >
              <template #icon>
                <NIcon><TrashOutline /></NIcon>
              </template>
              清空
            </NButton>
          </NFlex>
        </template>

        <NScrollbar style="max-height: 350px">
          <NFlex
            v-if="toolsStore.concatFiles.length === 0"
            justify="center"
            style="padding: 80px 0"
          >
            <NEmpty description="拖放或点击添加要拼接的视频">
              <template #extra>
                <NButton type="primary" @click="handleSelectFiles">
                  <template #icon>
                    <NIcon><AddOutline /></NIcon>
                  </template>
                  添加文件
                </NButton>
              </template>
            </NEmpty>
          </NFlex>

          <NList v-else hoverable>
            <NListItem v-for="(file, index) in toolsStore.concatFiles" :key="file.id">
              <template #prefix>
                <NFlex vertical align="center" :gap="2">
                  <NButton
                    size="tiny"
                    quaternary
                    circle
                    :disabled="index === 0"
                    @click="moveFile(index, 'up')"
                  >
                    <template #icon>
                      <NIcon size="16"><ArrowUpOutline /></NIcon>
                    </template>
                  </NButton>
                  <NTag :bordered="false" size="small">{{ index + 1 }}</NTag>
                  <NButton
                    size="tiny"
                    quaternary
                    circle
                    :disabled="index === toolsStore.concatFiles.length - 1"
                    @click="moveFile(index, 'down')"
                  >
                    <template #icon>
                      <NIcon size="16"><ArrowDownOutline /></NIcon>
                    </template>
                  </NButton>
                </NFlex>
              </template>

              <NThing :title="file.name">
                <template #description>
                  <NFlex :gap="16">
                    <NText depth="3" style="font-size: 12px">
                      {{ file.path }}
                    </NText>
                  </NFlex>
                </template>
                <template #header-extra>
                  <NFlex :gap="8">
                    <NTag v-if="file.duration" size="small" :bordered="false">
                      {{ formatDuration(file.duration) }}
                    </NTag>
                    <NTag v-if="file.size" size="small" :bordered="false" type="info">
                      {{ formatFileSize(file.size) }}
                    </NTag>
                  </NFlex>
                </template>
              </NThing>

              <template #suffix>
                <NButton size="small" quaternary circle @click="removeFile(file.id)">
                  <template #icon>
                    <NIcon><TrashOutline /></NIcon>
                  </template>
                </NButton>
              </template>
            </NListItem>
          </NList>
        </NScrollbar>
      </NCard>

      <!-- 底部：配置和操作 -->
      <NCard>
        <NFlex justify="space-between" align="center">
          <NFlex align="center" :gap="16" wrap>
            <NFlex align="center" :gap="8">
              <NText>拼接模式:</NText>
              <NSelect
                :value="toolsStore.concatConfig.mode"
                :options="modeOptions"
                style="width: 260px"
                @update:value="toolsStore.setConcatConfig({ mode: $event })"
              />
            </NFlex>
            <NFlex align="center" :gap="8">
              <NText>输出格式:</NText>
              <NSelect
                :value="toolsStore.concatConfig.format"
                :options="formatOptions"
                style="width: 140px"
                @update:value="toolsStore.setConcatConfig({ format: $event })"
              />
            </NFlex>
            <NFlex align="center" :gap="8">
              <NText>输出路径:</NText>
              <NInput
                :value="toolsStore.concatConfig.outputPath"
                placeholder="选择输出路径"
                readonly
                style="width: 280px"
              />
              <NButton @click="handleSelectOutput">浏览</NButton>
            </NFlex>
          </NFlex>

          <NButton
            type="primary"
            size="large"
            :disabled="toolsStore.concatFiles.length < 2 || !toolsStore.concatConfig.outputPath"
            :loading="isLoading"
            @click="handleConcat"
          >
            开始拼接
          </NButton>
        </NFlex>
      </NCard>
    </NFlex>
  </DropZone>
</template>
