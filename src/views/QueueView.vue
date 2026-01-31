<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { useNotification, useMessage } from 'naive-ui'
import { useRoute, useRouter } from 'vue-router'
import { useTasksStore, useFFmpegStore, useSettingsStore } from '@/stores'
import type { TranscodeTask } from '@/types'
import {
  PlayOutline,
  TrashOutline,
  CloseOutline,
  FolderOpenOutline,
  DocumentOutline
} from '@vicons/ionicons5'

interface TranscodeProgress {
  taskId: string
  progress: number
  frame?: number
  fps?: number
  time?: string
  speed?: string
  size?: number
  bitrate?: string
}

interface TranscodeResult {
  taskId: string
  success: boolean
  outputPath?: string
  outputSize?: number
  error?: string
}

const tasksStore = useTasksStore()
const ffmpegStore = useFFmpegStore()
const settingsStore = useSettingsStore()
const route = useRoute()
const router = useRouter()
const notification = useNotification()
const message = useMessage()

// 当前是否正在执行任务
const isProcessing = ref(false)

// 当前正在处理的任务ID集合（支持多任务并行）
const runningTaskIds = ref<Set<string>>(new Set())

// 事件监听器清理函数
let unlistenProgress: UnlistenFn | null = null

// 计算属性：获取最大并行数
const maxConcurrent = computed(() => settingsStore.queueConfig.maxConcurrent || 1)

// 计算下一批待处理任务
const pendingTasksToStart = computed(() => {
  const currentRunning = runningTaskIds.value.size
  const availableSlots = maxConcurrent.value - currentRunning
  if (availableSlots <= 0) return []
  return tasksStore.pendingTasks.slice(0, availableSlots)
})

// 监听进度事件
async function setupProgressListener() {
  unlistenProgress = await listen<TranscodeProgress>('transcode-progress', (event) => {
    const progress = event.payload
    tasksStore.setTaskProgress(
      progress.taskId,
      progress.progress,
      progress.speed,
      progress.time ? parseTimeToSeconds(progress.time) : undefined,
      progress.size ?? undefined
    )
  })
}

// 解析时间字符串为秒数
function parseTimeToSeconds(timeStr: string): number {
  const parts = timeStr.split(':')
  if (parts.length !== 3) return 0
  const hours = parseFloat(parts[0]) || 0
  const minutes = parseFloat(parts[1]) || 0
  const seconds = parseFloat(parts[2]) || 0
  return hours * 3600 + minutes * 60 + seconds
}

// 执行单个任务
async function executeTask(task: TranscodeTask) {
  if (!ffmpegStore.isReady) {
    message.error('FFmpeg 未就绪')
    return
  }

  console.log('[QueueView] 开始执行任务:', task.id, task.name)
  runningTaskIds.value.add(task.id)
  tasksStore.setTaskStatus(task.id, 'running')

  try {
    const config = {
      outputConfig: {
        format: task.format,
        suffix: '',
        outputDir: '',
        useTimestamp: false
      },
      videoOptions: task.videoOptions,
      audioOptions: task.audioOptions
    }

    console.log('[QueueView] 调用 start_transcode:', {
      taskId: task.id,
      ffmpegPath: ffmpegStore.config.ffmpegPath,
      inputPath: task.inputPath,
      outputPath: task.outputPath
    })

    const result = await invoke<TranscodeResult>('start_transcode', {
      taskId: task.id,
      ffmpegPath: ffmpegStore.config.ffmpegPath,
      inputPath: task.inputPath,
      outputPath: task.outputPath,
      config
    })

    console.log('[QueueView] 任务完成:', result)

    if (result.success) {
      tasksStore.setTaskStatus(task.id, 'completed')
      tasksStore.setTaskProgress(task.id, 100)
      if (result.outputSize) {
        tasksStore.updateTask(task.id, { outputSize: result.outputSize })
      }

      notification.success({
        title: '转码完成',
        content: `${task.name} 已完成转码`,
        duration: 3000
      })
    } else {
      throw new Error(result.error || '转码失败')
    }
  } catch (error) {
    console.error('[QueueView] 任务失败:', error)
    const errorMsg = error instanceof Error ? error.message : String(error)
    tasksStore.setTaskStatus(task.id, 'failed')
    tasksStore.updateTask(task.id, { error: errorMsg })

    notification.error({
      title: '转码失败',
      content: `${task.name}: ${errorMsg}`,
      duration: 5000
    })
  } finally {
    runningTaskIds.value.delete(task.id)
    // 任务完成后检查是否有更多待处理任务
    scheduleNextTasks()
  }
}

// 调度下一批任务
function scheduleNextTasks() {
  if (!isProcessing.value) return
  
  const tasksToStart = pendingTasksToStart.value
  if (tasksToStart.length === 0) {
    // 没有更多待处理任务，检查是否全部完成
    if (runningTaskIds.value.size === 0) {
      isProcessing.value = false
      console.log('[QueueView] 所有任务已完成')
    }
    return
  }

  // 并行启动多个任务
  for (const task of tasksToStart) {
    executeTask(task)
  }
}

// 处理任务队列（支持并行）
async function processQueue() {
  if (isProcessing.value) return
  if (tasksStore.pendingTasks.length === 0) return

  isProcessing.value = true
  console.log('[QueueView] 开始处理队列，最大并行数:', maxConcurrent.value)
  
  scheduleNextTasks()
}

// 开始所有待处理任务
function startAllTasks() {
  if (tasksStore.pendingTasks.length === 0) return
  processQueue()
}

// 清除已完成任务
function clearCompleted() {
  tasksStore.clearCompletedTasks()
}

// 删除单个任务
function removeTask(taskId: string) {
  tasksStore.removeTask(taskId)
}

// 开始单个任务
async function startSingleTask(task: TranscodeTask) {
  if (runningTaskIds.value.has(task.id)) {
    message.warning('该任务已在执行中')
    return
  }

  // 如果当前并行数已满，提示用户
  if (runningTaskIds.value.size >= maxConcurrent.value) {
    message.warning(`已达到最大并行数 ${maxConcurrent.value}，请等待当前任务完成`)
    return
  }

  isProcessing.value = true
  executeTask(task)
}

// 打开文件所在文件夹
async function openFolder(filePath: string) {
  try {
    const { revealItemInDir } = await import('@tauri-apps/plugin-opener')
    await revealItemInDir(filePath)
  } catch (error) {
    console.error('打开文件夹失败:', error)
    message.error('打开文件夹失败')
  }
}

// 打开文件
async function openFile(filePath: string) {
  try {
    const { openPath } = await import('@tauri-apps/plugin-opener')
    await openPath(filePath)
  } catch (error) {
    console.error('打开文件失败:', error)
    message.error('打开文件失败')
  }
}

// 获取状态显示文本
function getStatusText(status: string): string {
  const statusMap: Record<string, string> = {
    pending: '等待中',
    running: '转码中',
    completed: '已完成',
    failed: '失败',
    paused: '已暂停',
    cancelled: '已取消'
  }
  return statusMap[status] || status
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

onMounted(() => {
  setupProgressListener()

  // 检查是否需要自动开始
  if (route.query.autoStart === 'true') {
    console.log('[QueueView] 检测到自动开始参数，开始处理队列')
    // 清除 URL 参数
    router.replace({ path: '/queue' })
    // 延迟一帧后开始执行，确保组件完全挂载
    setTimeout(() => {
      if (tasksStore.pendingTasks.length > 0 && !isProcessing.value) {
        processQueue()
      }
    }, 100)
  }
})

onUnmounted(() => {
  if (unlistenProgress) {
    unlistenProgress()
  }
})

// 当有新任务添加时自动开始处理
watch(
  () => tasksStore.pendingTasks.length,
  (newLen, oldLen) => {
    if (newLen > oldLen && !isProcessing.value && tasksStore.runningTasks.length === 0) {
      // 有新任务且当前没有在处理，自动开始
      processQueue()
    }
  }
)
</script>

<template>
  <div class="queue-view">
    <div class="queue-header">
      <NFlex justify="space-between" align="center" style="width: 100%">
        <NText depth="3">
          共 {{ tasksStore.tasks.length }} 个任务， {{ tasksStore.pendingTasks.length }} 个等待中，
          {{ tasksStore.runningTasks.length }} 个进行中
        </NText>
        <NFlex>
          <NButton
            size="small"
            :disabled="tasksStore.pendingTasks.length === 0 || isProcessing"
            @click="startAllTasks"
          >
            <template #icon
              ><NIcon><PlayOutline /></NIcon
            ></template>
            全部开始
          </NButton>
          <NButton
            size="small"
            :disabled="tasksStore.completedTasks.length === 0"
            @click="clearCompleted"
          >
            <template #icon
              ><NIcon><TrashOutline /></NIcon
            ></template>
            清除已完成
          </NButton>
        </NFlex>
      </NFlex>
    </div>

    <NEmpty v-if="tasksStore.tasks.length === 0" description="暂无任务" class="empty-state" />

    <NScrollbar v-else class="task-list-scroll">
      <div class="task-list">
        <NCard
          v-for="task in tasksStore.tasks"
          :key="task.id"
          :title="task.name"
          size="small"
          :class="{ selected: tasksStore.selectedTaskId === task.id }"
          @click="tasksStore.selectTask(task.id)"
        >
          <template #header-extra>
            <NFlex align="center" :gap="8">
              <NTag
                :type="
                  task.status === 'completed'
                    ? 'success'
                    : task.status === 'failed'
                      ? 'error'
                      : task.status === 'running'
                        ? 'info'
                        : 'default'
                "
                size="small"
              >
                {{ getStatusText(task.status) }}
              </NTag>
              <NButton
                size="tiny"
                quaternary
                circle
                :disabled="task.status === 'running'"
                @click.stop="removeTask(task.id)"
              >
                <template #icon>
                  <NIcon><CloseOutline /></NIcon>
                </template>
              </NButton>
            </NFlex>
          </template>

          <NFlex vertical :gap="8" style="margin: 8px 0">
            <NFlex class="task-path" :gap="4">
              <NText depth="3" style="font-size: 11px">输入: </NText>
              <NText depth="2" style="font-size: 12px">{{ task.inputPath }}</NText>
            </NFlex>
            <NFlex class="task-path" :gap="4">
              <NText depth="3" style="font-size: 11px">输出: </NText>
              <NText depth="2" style="font-size: 12px">{{ task.outputPath }}</NText>
            </NFlex>
          </NFlex>

          <NProgress
            v-if="task.status !== 'pending'"
            type="line"
            :percentage="Number(task.progress.toFixed(1))"
            :height="6"
            :border-radius="3"
            :status="
              task.status === 'failed'
                ? 'error'
                : task.status === 'completed'
                  ? 'success'
                  : undefined
            "
            :processing="task.status === 'running'"
          />

          <template #action>
            <NFlex justify="space-between" align="center">
              <NFlex :gap="12">
                <span v-if="task.speed">速度: {{ task.speed }}</span>
                <span v-if="task.eta">剩余: {{ Math.round(task.eta) }}s</span>
                <span v-if="task.outputSize">大小: {{ formatFileSize(task.outputSize) }}</span>
              </NFlex>

              <NFlex :gap="4">
                <NButton
                  v-if="task.status === 'pending'"
                  size="small"
                  tertiary
                  type="primary"
                  :disabled="isProcessing"
                  @click.stop="startSingleTask(task)"
                >
                  <template #icon>
                    <NIcon><PlayOutline /></NIcon>
                  </template>
                  开始
                </NButton>

                <template v-if="task.status === 'completed'">
                  <NTooltip>
                    <template #trigger>
                      <NButton size="small" tertiary @click.stop="openFolder(task.outputPath)">
                        <template #icon>
                          <NIcon><FolderOpenOutline /></NIcon>
                        </template>
                      </NButton>
                    </template>
                    打开文件夹
                  </NTooltip>
                  <NTooltip>
                    <template #trigger>
                      <NButton size="small" tertiary @click.stop="openFile(task.outputPath)">
                        <template #icon>
                          <NIcon><DocumentOutline /></NIcon>
                        </template>
                      </NButton>
                    </template>
                    打开文件
                  </NTooltip>
                </template>
              </NFlex>
            </NFlex>
            <span v-if="task.error" class="task-error">{{ task.error }}</span>
          </template>
        </NCard>
      </div>
    </NScrollbar>
  </div>
</template>

<style scoped>
.queue-view {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: 100%;
  height: 100%;
}

.queue-header {
  display: flex;
  justify-content: flex-end;
}

.empty-state {
  margin-top: 60px;
}

.task-list-scroll {
  flex: 1;
  overflow: auto;
}

.task-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding-right: 8px;
}

.task-path {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  line-height: 1.4;
}

.task-error {
  color: var(--n-error-color);
  font-size: 12px;
}
</style>
