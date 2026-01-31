<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { useRouter } from 'vue-router'
import { useFFmpegStore, useTasksStore } from '@/stores'
import { SyncOutline, CheckmarkCircleOutline, AlertCircleOutline } from '@vicons/ionicons5'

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

const ffmpegStore = useFFmpegStore()
const tasksStore = useTasksStore()
const router = useRouter()

const isHovered = ref(false)
const currentProgress = ref<TranscodeProgress | null>(null)

let unlistenProgress: UnlistenFn | null = null

// 计算当前状态
const hasRunningTasks = computed(() => tasksStore.runningTasks.length > 0)
const currentTask = computed(() => tasksStore.runningTasks[0])
const displayProgress = computed(() => {
  if (currentProgress.value) {
    return Math.round(currentProgress.value.progress)
  }
  if (currentTask.value) {
    return Math.round(currentTask.value.progress)
  }
  return 0
})

// 状态显示
const statusInfo = computed(() => {
  if (hasRunningTasks.value) {
    return {
      type: 'info' as const,
      icon: 'progress',
      text: `转码中 ${displayProgress.value}%`,
      tooltip: `${currentTask.value?.name || '任务'} - ${displayProgress.value}%`
    }
  }
  if (ffmpegStore.isDetecting) {
    return {
      type: 'default' as const,
      icon: 'loading',
      text: '检测中...',
      tooltip: '正在检测 FFmpeg'
    }
  }
  if (ffmpegStore.isValid) {
    return {
      type: 'primary' as const,
      icon: 'success',
      text: 'FFmpeg 就绪',
      tooltip: `FFmpeg ${ffmpegStore.config.version || ''}`
    }
  }
  return {
    type: 'warning' as const,
    icon: 'warning',
    text: '未检测到 FFmpeg',
    tooltip: '点击检测 FFmpeg'
  }
})

async function handleClick() {
  if (hasRunningTasks.value) {
    // 点击跳转到队列页面
    router.push('/queue')
  } else if (!ffmpegStore.isValid) {
    await ffmpegStore.detectSystemFFmpeg()
  }
}

onMounted(async () => {
  unlistenProgress = await listen<TranscodeProgress>('transcode-progress', (event) => {
    currentProgress.value = event.payload
  })
})

onUnmounted(() => {
  if (unlistenProgress) {
    unlistenProgress()
  }
})
</script>

<template>
  <NTooltip :disabled="isHovered">
    <template #trigger>
      <NButton
        class="fab-button"
        :class="{ 'is-hovered': isHovered }"
        :type="statusInfo.type"
        :circle="!isHovered && !hasRunningTasks"
        :round="isHovered || hasRunningTasks"
        size="large"
        @mouseenter="isHovered = true"
        @mouseleave="isHovered = false"
        @click="handleClick"
      >
        <template #icon>
          <!-- 进度圆环 -->
          <NProgress
            v-if="hasRunningTasks"
            type="circle"
            :percentage="displayProgress"
            :stroke-width="10"
            :show-indicator="false"
            style="width: 20px; height: 20px"
          />
          <!-- 加载图标 -->
          <NIcon v-else-if="statusInfo.icon === 'loading'" class="spin">
            <SyncOutline />
          </NIcon>
          <!-- 成功图标 -->
          <NIcon v-else-if="statusInfo.icon === 'success'">
            <CheckmarkCircleOutline />
          </NIcon>
          <!-- 警告图标 -->
          <NIcon v-else>
            <AlertCircleOutline />
          </NIcon>
        </template>
        <span v-if="isHovered || hasRunningTasks" class="fab-text">
          {{ statusInfo.text }}
        </span>
      </NButton>
    </template>
    {{ statusInfo.tooltip }}
  </NTooltip>
</template>

<style scoped>
.fab-button {
  position: fixed;
  right: 24px;
  bottom: 24px;
  z-index: 100;
  transition: all 0.25s ease;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.15);
}

.fab-button:hover {
  box-shadow: 0 6px 16px rgba(0, 0, 0, 0.2);
}

.fab-text {
  margin-left: 4px;
  white-space: nowrap;
}

.spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}
</style>
