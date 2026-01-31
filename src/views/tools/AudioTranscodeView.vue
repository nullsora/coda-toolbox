<script setup lang="ts">
import { ref, computed, reactive } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useMessage } from 'naive-ui'
import {
  AddOutline,
  TrashOutline,
  PlayOutline,
  MusicalNotesOutline,
  InformationCircleOutline
} from '@vicons/ionicons5'
import { useFFmpegStore, useTasksStore } from '@/stores'
import { useRouter } from 'vue-router'
import DropZone from '@/components/DropZone.vue'
import { sampleRateOptions, channelOptions } from '@/constants/transcodeOptions'
import type { MediaInfo, AudioEncoder as FFmpegAudioEncoder, ContainerFormat } from '@/types'

const ffmpegStore = useFFmpegStore()
const tasksStore = useTasksStore()
const router = useRouter()
const message = useMessage()
const dropZoneRef = ref<InstanceType<typeof DropZone> | null>(null)

// 文件过滤器
const fileFilters = [
  {
    name: '音频文件',
    extensions: ['mp3', 'wav', 'flac', 'aac', 'ogg', 'm4a', 'wma', 'opus', 'ac3', 'dts', 'ape']
  },
  {
    name: '视频文件（提取音频）',
    extensions: ['mp4', 'mkv', 'avi', 'mov', 'webm', 'ts', 'flv']
  }
]

// 输出格式选项
const outputFormatOptions = [
  { label: 'MP3', value: 'mp3' },
  { label: 'AAC (M4A)', value: 'm4a' },
  { label: 'FLAC (无损)', value: 'flac' },
  { label: 'WAV (无损)', value: 'wav' },
  { label: 'OGG (Vorbis)', value: 'ogg' },
  { label: 'Opus', value: 'opus' }
]

// 音频文件列表
interface AudioFileItem {
  id: string
  path: string
  name: string
  duration?: number
  sampleRate?: number
  channels?: number
  codec?: string
}

const audioFiles = ref<AudioFileItem[]>([])

// 音频设置类型
interface AudioSettingsType {
  encoder: FFmpegAudioEncoder
  bitrate: number
  sampleRate: number
  channels: number
  outputFormat: ContainerFormat
  outputDir: string
  loudnormEnabled: boolean
  targetLufs: number
  loudnessRange: number
  truePeak: number
}

// 音频设置
const audioSettings = reactive<AudioSettingsType>({
  encoder: 'aac',
  bitrate: 192,
  sampleRate: 48000,
  channels: 2,
  outputFormat: 'm4a',
  outputDir: '',
  // 响度均衡
  loudnormEnabled: false,
  targetLufs: -14,
  loudnessRange: 7,
  truePeak: -2
})

// 响度均衡预设
const loudnormPresets = [
  { label: '流媒体', value: 'streaming', lufs: -14, lra: 11, tp: -1 },
  { label: '广播电视 (EBU R128)', value: 'broadcast', lufs: -23, lra: 7, tp: -1 },
  { label: '电影 (ATSC A/85)', value: 'film', lufs: -24, lra: 7, tp: -2 },
  { label: '播客', value: 'podcast', lufs: -16, lra: 8, tp: -1 },
  { label: '自定义', value: 'custom', lufs: -14, lra: 7, tp: -2 }
]

const selectedPreset = computed({
  get: () => {
    const preset = loudnormPresets.find(
      (p) =>
        p.lufs === audioSettings.targetLufs &&
        p.lra === audioSettings.loudnessRange &&
        p.tp === audioSettings.truePeak
    )
    return preset?.value || 'custom'
  },
  set: (value: string) => {
    const preset = loudnormPresets.find((p) => p.value === value)
    if (preset) {
      audioSettings.targetLufs = preset.lufs
      audioSettings.loudnessRange = preset.lra
      audioSettings.truePeak = preset.tp
    }
  }
})

const presetOptions = loudnormPresets.map((p) => ({ label: p.label, value: p.value }))

// 根据输出格式自动选择编码器
const encoderForFormat: Record<string, FFmpegAudioEncoder> = {
  mp3: 'libmp3lame',
  m4a: 'aac',
  flac: 'flac',
  wav: 'pcm_s16le',
  ogg: 'libvorbis',
  opus: 'libopus'
}

// 监听格式变化，自动选择编码器
function onFormatChange(format: string) {
  audioSettings.outputFormat = format as ContainerFormat
  audioSettings.encoder = encoderForFormat[format] || 'aac'
}

// 是否为无损格式
const isLossless = computed(() => {
  return ['flac', 'wav'].includes(audioSettings.outputFormat)
})

// 处理文件添加
async function handleFilesAdded(paths: string[]) {
  for (const path of paths) {
    await addFileAndLoadInfo(path)
  }
}

// 添加文件并加载信息
async function addFileAndLoadInfo(filePath: string) {
  if (!ffmpegStore.isReady) {
    message.warning('请先配置 FFmpeg')
    return
  }

  const fileName = filePath.split(/[\\/]/).pop() || filePath
  const id = `${Date.now()}-${Math.random().toString(36).slice(2)}`

  // 先添加到列表
  const fileItem: AudioFileItem = {
    id,
    path: filePath,
    name: fileName
  }
  audioFiles.value.push(fileItem)

  // 加载媒体信息
  try {
    const ffprobePath =
      ffmpegStore.ffprobePath || ffmpegStore.ffmpegPath.replace('ffmpeg', 'ffprobe')
    const info = await invoke<MediaInfo>('get_media_info', {
      ffprobePath,
      filePath
    })

    // 更新文件信息
    const file = audioFiles.value.find((f) => f.id === id)
    if (file && info.audioStreams.length > 0) {
      const audio = info.audioStreams[0]
      file.duration = info.duration
      file.sampleRate = audio.sampleRate
      file.channels = audio.channels
      file.codec = audio.codec
    }
  } catch (error) {
    console.error('加载文件信息失败:', error)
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
  const idx = audioFiles.value.findIndex((f) => f.id === id)
  if (idx > -1) {
    audioFiles.value.splice(idx, 1)
  }
}

// 清空文件
function clearFiles() {
  audioFiles.value = []
}

// 生成输出路径
function generateOutputPath(inputPath: string): string {
  const lastDot = inputPath.lastIndexOf('.')
  const lastSlash = Math.max(inputPath.lastIndexOf('/'), inputPath.lastIndexOf('\\'))
  const baseName = lastDot > lastSlash ? inputPath.substring(0, lastDot) : inputPath
  const dir = lastSlash > -1 ? inputPath.substring(0, lastSlash + 1) : ''
  const fileName = lastSlash > -1 ? baseName.substring(lastSlash + 1) : baseName

  const outputDir = audioSettings.outputDir || dir
  const ext = audioSettings.outputFormat

  return `${outputDir}${fileName}_${Date.now()}.${ext}`
}

// 添加到队列并开始
async function handleAddAndStart() {
  if (audioFiles.value.length === 0) {
    message.warning('请先添加音频文件')
    return
  }

  if (!ffmpegStore.isReady) {
    message.error('FFmpeg 未就绪，请先在设置中配置 FFmpeg 路径')
    return
  }

  // 为每个文件创建任务
  for (const file of audioFiles.value) {
    const outputPath = generateOutputPath(file.path)

    tasksStore.addTask({
      name: file.name,
      inputPath: file.path,
      outputPath,
      format: audioSettings.outputFormat,
      videoOptions: {
        encoder: 'copy', // 不处理视频
        preset: 'medium',
        rateControl: 'crf',
        crf: 23,
        bitrate: 5000,
        maxBitrate: 8000,
        bufferSize: 10000,
        pixelFormat: 'yuv420p',
        filters: {
          scale: { enabled: false, width: 1920, height: -1, algorithm: 'lanczos', keepAspectRatio: true },
          fps: { enabled: false, fps: 30 },
          crop: { enabled: false, width: 1920, height: 1080, x: 0, y: 0 },
          colorSpace: { enabled: false, colorSpace: 'bt709', colorTransfer: 'bt709', colorPrimaries: 'bt709' },
          deinterlace: { enabled: false, mode: 'yadif' }
        }
      },
      audioOptions: {
        encoder: audioSettings.encoder,
        bitrate: audioSettings.bitrate,
        sampleRate: audioSettings.sampleRate,
        channels: audioSettings.channels,
        loudnorm: audioSettings.loudnormEnabled
          ? {
              enabled: true,
              targetLufs: audioSettings.targetLufs,
              loudnessRange: audioSettings.loudnessRange,
              truePeak: audioSettings.truePeak
            }
          : { enabled: false, targetLufs: -14, loudnessRange: 7, truePeak: -2 }
      },
      priority: 'normal'
    })
  }

  message.success(`已添加 ${audioFiles.value.length} 个任务到队列`)
  audioFiles.value = []

  // 跳转到队列页面
  router.push({ path: '/queue', query: { autoStart: 'true' } })
}

// 格式化时长
function formatDuration(seconds?: number): string {
  if (!seconds) return '-'
  const m = Math.floor(seconds / 60)
  const s = Math.floor(seconds % 60)
  return `${m}:${s.toString().padStart(2, '0')}`
}
</script>

<template>
  <DropZone
    ref="dropZoneRef"
    :filters="fileFilters"
    message="拖放音频文件"
    hint="或点击添加"
    :multiple="true"
    @files-added="handleFilesAdded"
    @error="handleDropError"
  >
    <NFlex vertical style="height: 100%; gap: 16px">
      <!-- 页面标题 -->
      <NPageHeader title="音频转码" subtitle="转换音频格式、调整码率和响度">
        <template #extra>
          <NStatistic label="文件数量" :value="audioFiles.length" />
        </template>
      </NPageHeader>

      <NFlex style="flex: 1; min-height: 0" :gap="16">
        <!-- 左侧：文件列表 -->
        <NCard title="音频文件" style="width: 320px">
          <template #header-extra>
            <NFlex :gap="8">
              <NButton size="small" @click="handleSelectFile">
                <template #icon>
                  <NIcon><AddOutline /></NIcon>
                </template>
                添加
              </NButton>
              <NButton size="small" :disabled="audioFiles.length === 0" @click="clearFiles">
                <template #icon>
                  <NIcon><TrashOutline /></NIcon>
                </template>
                清空
              </NButton>
            </NFlex>
          </template>

          <NScrollbar style="max-height: 400px">
            <NFlex v-if="audioFiles.length === 0" justify="center" style="padding: 60px 0">
              <NEmpty description="拖放或点击添加音频文件" />
            </NFlex>

            <NList v-else hoverable>
              <NListItem v-for="file in audioFiles" :key="file.id">
                <NThing>
                  <template #avatar>
                    <NIcon size="24"><MusicalNotesOutline /></NIcon>
                  </template>
                  <template #header>{{ file.name }}</template>
                  <template #description>
                    <NFlex :gap="8">
                      <NTag v-if="file.codec" size="small" :bordered="false">
                        {{ file.codec }}
                      </NTag>
                      <NTag v-if="file.sampleRate" size="small" :bordered="false" type="info">
                        {{ file.sampleRate / 1000 }}kHz
                      </NTag>
                      <NTag v-if="file.channels" size="small" :bordered="false" type="success">
                        {{ file.channels }}ch
                      </NTag>
                      <NTag v-if="file.duration" size="small" :bordered="false" type="warning">
                        {{ formatDuration(file.duration) }}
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

        <!-- 右侧：音频设置 -->
        <NCard title="转码设置" style="flex: 1">
          <NScrollbar style="max-height: 400px">
            <NForm label-placement="left" label-width="100">
              <NFormItem label="输出格式">
                <NSelect
                  :value="audioSettings.outputFormat"
                  :options="outputFormatOptions"
                  @update:value="onFormatChange"
                />
              </NFormItem>

              <template v-if="!isLossless">
                <NFormItem label="码率">
                  <NInputNumber
                    v-model:value="audioSettings.bitrate"
                    :min="32"
                    :max="512"
                    style="width: 100%"
                  >
                    <template #suffix>kbps</template>
                  </NInputNumber>
                </NFormItem>
              </template>

              <NFormItem label="采样率">
                <NSelect v-model:value="audioSettings.sampleRate" :options="sampleRateOptions" />
              </NFormItem>

              <NFormItem label="声道">
                <NSelect v-model:value="audioSettings.channels" :options="channelOptions" />
              </NFormItem>

              <!-- 响度均衡 -->
              <NDivider style="margin: 12px 0">
                <NText depth="3" style="font-size: 12px">响度均衡 (Loudnorm)</NText>
              </NDivider>

              <NFormItem label="启用">
                <NSwitch v-model:value="audioSettings.loudnormEnabled" />
                <NTooltip>
                  <template #trigger>
                    <NIcon style="margin-left: 8px; cursor: help">
                      <InformationCircleOutline />
                    </NIcon>
                  </template>
                  响度均衡可统一音频响度，常用于广播和流媒体平台
                </NTooltip>
              </NFormItem>

              <template v-if="audioSettings.loudnormEnabled">
                <NFormItem label="预设">
                  <NSelect v-model:value="selectedPreset" :options="presetOptions" />
                </NFormItem>

                <NFormItem label="目标响度">
                  <NSlider
                    v-model:value="audioSettings.targetLufs"
                    :min="-70"
                    :max="-5"
                    :step="0.1"
                    style="flex: 1"
                  />
                  <NInputNumber
                    v-model:value="audioSettings.targetLufs"
                    :min="-70"
                    :max="-5"
                    :step="0.1"
                    size="small"
                    style="width: 100px; margin-left: 12px"
                  >
                    <template #suffix>LUFS</template>
                  </NInputNumber>
                </NFormItem>

                <NFormItem label="响度范围">
                  <NSlider
                    v-model:value="audioSettings.loudnessRange"
                    :min="1"
                    :max="50"
                    :step="0.1"
                    style="flex: 1"
                  />
                  <NInputNumber
                    v-model:value="audioSettings.loudnessRange"
                    :min="1"
                    :max="50"
                    :step="0.1"
                    size="small"
                    style="width: 100px; margin-left: 12px"
                  >
                    <template #suffix>LU</template>
                  </NInputNumber>
                </NFormItem>

                <NFormItem label="真实峰值">
                  <NSlider
                    v-model:value="audioSettings.truePeak"
                    :min="-9"
                    :max="0"
                    :step="0.1"
                    style="flex: 1"
                  />
                  <NInputNumber
                    v-model:value="audioSettings.truePeak"
                    :min="-9"
                    :max="0"
                    :step="0.1"
                    size="small"
                    style="width: 100px; margin-left: 12px"
                  >
                    <template #suffix>dBTP</template>
                  </NInputNumber>
                </NFormItem>
              </template>
            </NForm>
          </NScrollbar>
        </NCard>
      </NFlex>

      <!-- 底部：操作按钮 -->
      <NCard>
        <NFlex justify="end" :gap="12">
          <NButton
            type="primary"
            size="large"
            :disabled="audioFiles.length === 0"
            @click="handleAddAndStart"
          >
            <template #icon>
              <NIcon><PlayOutline /></NIcon>
            </template>
            添加到队列并开始
          </NButton>
        </NFlex>
      </NCard>
    </NFlex>
  </DropZone>
</template>
