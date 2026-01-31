<script setup lang="ts">
import { ref, computed, h } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { save } from '@tauri-apps/plugin-dialog'
import { useMessage, NButton, NCheckbox, NIcon, NSelect, type DataTableColumns } from 'naive-ui'
import {
  AddOutline,
  TrashOutline,
  VideocamOutline,
  MusicalNotesOutline,
  TextOutline
} from '@vicons/ionicons5'
import { useToolsStore, useFFmpegStore } from '@/stores'
import DropZone from '@/components/DropZone.vue'
import type { MediaInfo } from '@/types'

const toolsStore = useToolsStore()
const ffmpegStore = useFFmpegStore()
const message = useMessage()
const dropZoneRef = ref<InstanceType<typeof DropZone> | null>(null)

const isLoading = ref(false)

// 文件过滤器
const fileFilters = [
  {
    name: '媒体文件',
    extensions: [
      'mp4', 'mkv', 'avi', 'mov', 'webm', 'ts', 'flv', 'm2ts', 'mts',
      'mp3', 'aac', 'flac', 'wav', 'ogg', 'm4a',
      'srt', 'ass', 'ssa', 'vtt'
    ]
  }
]

// 格式选项
const formatOptions = [
  { label: 'MKV (Matroska)', value: 'mkv' },
  { label: 'MP4', value: 'mp4' },
  { label: 'WebM', value: 'webm' },
  { label: 'MOV', value: 'mov' }
]

// 混流文件项（每个文件一行，包含三个轨道选择）
interface MixFileRow {
  id: string
  name: string
  path: string
  // 视频轨道选项
  videoTracks: Array<{ index: number; label: string; codec: string }>
  selectedVideoTrack: number | null
  includeVideo: boolean
  // 音频轨道选项
  audioTracks: Array<{ index: number; label: string; codec: string }>
  selectedAudioTrack: number | null
  includeAudio: boolean
  // 字幕轨道选项
  subtitleTracks: Array<{ index: number; label: string; codec: string }>
  selectedSubtitleTrack: number | null
  includeSubtitle: boolean
}

const mixFileRows = ref<MixFileRow[]>([])

// 处理文件添加
async function handleFilesAdded(paths: string[]) {
  for (const path of paths) {
    await addFileAndLoadTracks(path)
  }
}

// 添加文件并加载轨道信息
async function addFileAndLoadTracks(filePath: string) {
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

    const fileName = filePath.split(/[\\/]/).pop() || filePath

    // 构建轨道列表
    const videoTracks = info.videoStreams.map((s, i) => ({
      index: i,
      label: `#${i + 1} ${s.codec} ${s.width}x${s.height}`,
      codec: s.codec
    }))

    const audioTracks = info.audioStreams.map((s, i) => ({
      index: info.videoStreams.length + i,
      label: `#${i + 1} ${s.codec} ${s.channels}ch ${s.language || ''}`.trim(),
      codec: s.codec
    }))

    const subtitleTracks = info.subtitleStreams.map((s, i) => ({
      index: info.videoStreams.length + info.audioStreams.length + i,
      label: `#${i + 1} ${s.codec} ${s.language || ''}`.trim(),
      codec: s.codec
    }))

    mixFileRows.value.push({
      id: `${Date.now()}-${Math.random().toString(36).slice(2)}`,
      name: fileName,
      path: filePath,
      videoTracks,
      selectedVideoTrack: videoTracks.length > 0 ? videoTracks[0].index : null,
      includeVideo: videoTracks.length > 0,
      audioTracks,
      selectedAudioTrack: audioTracks.length > 0 ? audioTracks[0].index : null,
      includeAudio: audioTracks.length > 0,
      subtitleTracks,
      selectedSubtitleTrack: subtitleTracks.length > 0 ? subtitleTracks[0].index : null,
      includeSubtitle: subtitleTracks.length > 0
    })
  } catch (error) {
    console.error('加载文件信息失败:', error)
    message.error(`加载文件信息失败: ${error}`)
  } finally {
    isLoading.value = false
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

// 移除文件
function removeFile(id: string) {
  const idx = mixFileRows.value.findIndex((f) => f.id === id)
  if (idx > -1) {
    mixFileRows.value.splice(idx, 1)
  }
}

// 清空所有文件
function clearFiles() {
  mixFileRows.value = []
}

// 选择输出路径
async function handleSelectOutput() {
  const result = await save({
    filters: [{ name: '视频文件', extensions: [toolsStore.muxConfig.format] }],
    defaultPath: `output.${toolsStore.muxConfig.format}`
  })
  if (result) {
    toolsStore.setMuxConfig({ outputPath: result })
  }
}

// 计算要混流的轨道数量
const selectedTrackCount = computed(() => {
  let count = 0
  mixFileRows.value.forEach((row) => {
    if (row.includeVideo && row.selectedVideoTrack !== null) count++
    if (row.includeAudio && row.selectedAudioTrack !== null) count++
    if (row.includeSubtitle && row.selectedSubtitleTrack !== null) count++
  })
  return count
})

// 执行混流
async function handleMix() {
  if (mixFileRows.value.length === 0) {
    message.warning('请至少添加一个文件')
    return
  }

  if (selectedTrackCount.value === 0) {
    message.warning('请至少选择一个轨道')
    return
  }

  if (!toolsStore.muxConfig.outputPath) {
    message.warning('请选择输出路径')
    return
  }

  isLoading.value = true
  try {
    // 构建轨道规格列表
    const trackSpecs: Array<{
      file_path: string
      track_index: number
      track_type: string
      output_ext: null
    }> = []

    mixFileRows.value.forEach((row) => {
      if (row.includeVideo && row.selectedVideoTrack !== null) {
        trackSpecs.push({
          file_path: row.path,
          track_index: row.selectedVideoTrack,
          track_type: 'video',
          output_ext: null
        })
      }
      if (row.includeAudio && row.selectedAudioTrack !== null) {
        trackSpecs.push({
          file_path: row.path,
          track_index: row.selectedAudioTrack,
          track_type: 'audio',
          output_ext: null
        })
      }
      if (row.includeSubtitle && row.selectedSubtitleTrack !== null) {
        trackSpecs.push({
          file_path: row.path,
          track_index: row.selectedSubtitleTrack,
          track_type: 'subtitle',
          output_ext: null
        })
      }
    })

    const result = await invoke<{
      success: boolean
      output_path?: string
      output_size?: number
      error?: string
    }>('mix_streams', {
      taskId: `mix-${Date.now()}`,
      ffmpegPath: ffmpegStore.ffmpegPath,
      tracks: trackSpecs,
      outputPath: toolsStore.muxConfig.outputPath,
      copyCodec: toolsStore.muxConfig.copyCodec
    })

    if (result.success) {
      message.success('混流完成')
    } else {
      message.error(result.error || '混流失败')
    }
  } catch (error) {
    console.error('混流失败:', error)
    message.error(`混流失败: ${error}`)
  } finally {
    isLoading.value = false
  }
}

// 表格列定义
const columns: DataTableColumns<MixFileRow> = [
  {
    title: '文件名',
    key: 'name',
    width: 200,
    ellipsis: { tooltip: true }
  },
  {
    title: '视频轨道',
    key: 'video',
    width: 200,
    render: (row) => {
      if (row.videoTracks.length === 0) {
        return h('span', { style: 'color: var(--n-text-color-3)' }, '无')
      }
      return h(
        'div',
        { style: 'display: flex; align-items: center; gap: 8px' },
        [
          h(NCheckbox, {
            checked: row.includeVideo,
            'onUpdate:checked': (val: boolean) => {
              row.includeVideo = val
            }
          }),
          row.videoTracks.length === 1
            ? h('span', row.videoTracks[0].label)
            : h(NSelect, {
                value: row.selectedVideoTrack,
                options: row.videoTracks.map((t) => ({ label: t.label, value: t.index })),
                size: 'small',
                style: 'width: 140px',
                disabled: !row.includeVideo,
                'onUpdate:value': (val: number) => {
                  row.selectedVideoTrack = val
                }
              })
        ]
      )
    }
  },
  {
    title: '音频轨道',
    key: 'audio',
    width: 220,
    render: (row) => {
      if (row.audioTracks.length === 0) {
        return h('span', { style: 'color: var(--n-text-color-3)' }, '无')
      }
      return h(
        'div',
        { style: 'display: flex; align-items: center; gap: 8px' },
        [
          h(NCheckbox, {
            checked: row.includeAudio,
            'onUpdate:checked': (val: boolean) => {
              row.includeAudio = val
            }
          }),
          row.audioTracks.length === 1
            ? h('span', row.audioTracks[0].label)
            : h(NSelect, {
                value: row.selectedAudioTrack,
                options: row.audioTracks.map((t) => ({ label: t.label, value: t.index })),
                size: 'small',
                style: 'width: 160px',
                disabled: !row.includeAudio,
                'onUpdate:value': (val: number) => {
                  row.selectedAudioTrack = val
                }
              })
        ]
      )
    }
  },
  {
    title: '字幕轨道',
    key: 'subtitle',
    width: 180,
    render: (row) => {
      if (row.subtitleTracks.length === 0) {
        return h('span', { style: 'color: var(--n-text-color-3)' }, '无')
      }
      return h(
        'div',
        { style: 'display: flex; align-items: center; gap: 8px' },
        [
          h(NCheckbox, {
            checked: row.includeSubtitle,
            'onUpdate:checked': (val: boolean) => {
              row.includeSubtitle = val
            }
          }),
          row.subtitleTracks.length === 1
            ? h('span', row.subtitleTracks[0].label)
            : h(NSelect, {
                value: row.selectedSubtitleTrack,
                options: row.subtitleTracks.map((t) => ({ label: t.label, value: t.index })),
                size: 'small',
                style: 'width: 120px',
                disabled: !row.includeSubtitle,
                'onUpdate:value': (val: number) => {
                  row.selectedSubtitleTrack = val
                }
              })
        ]
      )
    }
  },
  {
    title: '操作',
    key: 'actions',
    width: 60,
    render: (row) =>
      h(
        NButton,
        {
          size: 'small',
          quaternary: true,
          circle: true,
          onClick: () => removeFile(row.id)
        },
        { icon: () => h(NIcon, null, { default: () => h(TrashOutline) }) }
      )
  }
]

// 轨道统计
const videoCount = computed(() =>
  mixFileRows.value.filter((r) => r.includeVideo && r.selectedVideoTrack !== null).length
)
const audioCount = computed(() =>
  mixFileRows.value.filter((r) => r.includeAudio && r.selectedAudioTrack !== null).length
)
const subtitleCount = computed(() =>
  mixFileRows.value.filter((r) => r.includeSubtitle && r.selectedSubtitleTrack !== null).length
)
</script>

<template>
  <DropZone
    ref="dropZoneRef"
    :filters="fileFilters"
    message="拖放媒体文件"
    hint="或点击添加"
    :multiple="true"
    @files-added="handleFilesAdded"
    @error="handleDropError"
  >
    <NFlex vertical style="height: 100%; gap: 16px">
      <!-- 页面标题 -->
      <NPageHeader title="视频混流" subtitle="将多个来源的轨道混流到一个容器中">
        <template #extra>
          <NStatistic label="将混流轨道">
            <NFlex :gap="16">
              <NTag type="info">
                <template #icon>
                  <NIcon><VideocamOutline /></NIcon>
                </template>
                {{ videoCount }}
              </NTag>
              <NTag type="success">
                <template #icon>
                  <NIcon><MusicalNotesOutline /></NIcon>
                </template>
                {{ audioCount }}
              </NTag>
              <NTag type="warning">
                <template #icon>
                  <NIcon><TextOutline /></NIcon>
                </template>
                {{ subtitleCount }}
              </NTag>
            </NFlex>
          </NStatistic>
        </template>
      </NPageHeader>

      <!-- 文件和轨道表格 -->
      <NCard style="flex: 1; min-height: 0">
        <template #header>
          <NFlex align="center" :gap="8">
            <span>源文件列表</span>
            <NText depth="3" style="font-size: 12px">
              （勾选要包含的轨道，多轨道时可选择使用哪条）
            </NText>
          </NFlex>
        </template>
        <template #header-extra>
          <NFlex :gap="8">
            <NButton size="small" @click="handleSelectFile" :loading="isLoading">
              <template #icon>
                <NIcon><AddOutline /></NIcon>
              </template>
              添加文件
            </NButton>
            <NButton size="small" :disabled="mixFileRows.length === 0" @click="clearFiles">
              <template #icon>
                <NIcon><TrashOutline /></NIcon>
              </template>
              清空
            </NButton>
          </NFlex>
        </template>

        <NSpin :show="isLoading">
          <NDataTable
            v-if="mixFileRows.length > 0"
            :columns="columns"
            :data="mixFileRows"
            :bordered="false"
            :single-line="false"
            :max-height="350"
          />
          <NFlex v-else justify="center" style="padding: 80px 0">
            <NEmpty description="拖放或点击添加源文件">
              <template #extra>
                <NButton type="primary" @click="handleSelectFile">
                  <template #icon>
                    <NIcon><AddOutline /></NIcon>
                  </template>
                  添加文件
                </NButton>
              </template>
            </NEmpty>
          </NFlex>
        </NSpin>
      </NCard>

      <!-- 底部：配置和操作 -->
      <NCard>
        <NFlex justify="space-between" align="center">
          <NFlex align="center" :gap="16">
            <NFlex align="center" :gap="8">
              <NText>输出格式:</NText>
              <NSelect
                :value="toolsStore.muxConfig.format"
                :options="formatOptions"
                style="width: 180px"
                @update:value="toolsStore.setMuxConfig({ format: $event })"
              />
            </NFlex>
            <NFlex align="center" :gap="8">
              <NText>输出路径:</NText>
              <NInput
                :value="toolsStore.muxConfig.outputPath"
                placeholder="选择输出路径"
                readonly
                style="width: 300px"
              />
              <NButton @click="handleSelectOutput">浏览</NButton>
            </NFlex>
            <NCheckbox
              :checked="toolsStore.muxConfig.copyCodec"
              @update:checked="toolsStore.setMuxConfig({ copyCodec: $event })"
            >
              保持原始编码
            </NCheckbox>
          </NFlex>

          <NButton
            type="primary"
            size="large"
            :disabled="selectedTrackCount === 0 || !toolsStore.muxConfig.outputPath"
            :loading="isLoading"
            @click="handleMix"
          >
            开始混流 ({{ selectedTrackCount }} 轨道)
          </NButton>
        </NFlex>
      </NCard>
    </NFlex>
  </DropZone>
</template>
