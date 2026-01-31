<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { CloudUploadOutline } from '@vicons/ionicons5'

interface FileFilter {
  name: string
  extensions: string[]
}

const props = withDefaults(
  defineProps<{
    filters?: FileFilter[]
    message?: string
    hint?: string
    multiple?: boolean
  }>(),
  {
    filters: () => [
      {
        name: '所有文件',
        extensions: ['*']
      }
    ],
    message: '拖放文件到此处',
    hint: '或点击选择文件',
    multiple: true
  }
)

const emit = defineEmits<{
  'files-added': [paths: string[]]
  error: [message: string]
}>()

const isDragging = ref(false)

// 验证文件扩展名
function validateExtension(path: string): boolean {
  const ext = path.split('.').pop()?.toLowerCase() || ''
  // 如果有 '*' 扩展名，接受所有文件
  const allExtensions = props.filters.flatMap((f) => f.extensions)
  if (allExtensions.includes('*')) return true
  return allExtensions.includes(ext)
}

async function handleSelectFiles() {
  const selected = await open({
    multiple: props.multiple,
    filters: props.filters
  })

  if (selected) {
    const paths = Array.isArray(selected) ? selected : [selected]
    if (paths.length > 0) {
      emit('files-added', paths)
    }
  }
}

function handleDrop(paths: string[]) {
  const validPaths = paths.filter(validateExtension)
  if (validPaths.length === 0) {
    emit('error', '不支持的文件类型')
    return
  }
  if (validPaths.length < paths.length) {
    emit('error', '部分文件类型不支持，已忽略')
  }
  emit('files-added', props.multiple ? validPaths : [validPaths[0]])
}

// Tauri 拖放事件处理
let unlistenDragDrop: (() => void) | null = null

onMounted(async () => {
  const appWindow = getCurrentWindow()

  unlistenDragDrop = await appWindow.onDragDropEvent((event) => {
    const { type } = event.payload
    if (type === 'enter' || type === 'over') {
      isDragging.value = true
    } else if (type === 'leave') {
      isDragging.value = false
    } else if (type === 'drop') {
      isDragging.value = false
      const paths = 'paths' in event.payload ? event.payload.paths : []
      if (paths.length > 0) {
        handleDrop(paths)
      }
    }
  })
})

onUnmounted(() => {
  unlistenDragDrop?.()
})

// 暴露方法供外部调用
defineExpose({
  openFilePicker: handleSelectFiles
})
</script>

<template>
  <div class="drop-zone-wrapper">
    <!-- 拖放遮罩层 -->
    <Transition name="fade">
      <div v-if="isDragging" class="drop-overlay">
        <div class="drop-overlay-content">
          <NIcon :size="64" class="drop-overlay-icon">
            <CloudUploadOutline />
          </NIcon>
          <p class="drop-overlay-text">释放文件以添加</p>
        </div>
      </div>
    </Transition>

    <!-- 插槽内容或默认拖放区域 -->
    <slot :open-file-picker="handleSelectFiles">
      <div class="drop-zone" @click="handleSelectFiles">
        <NIcon :size="56" class="drop-icon">
          <CloudUploadOutline />
        </NIcon>
        <p class="drop-text">{{ message }}</p>
        <p class="drop-hint">{{ hint }}</p>
      </div>
    </slot>
  </div>
</template>

<style scoped>
.drop-zone-wrapper {
  position: relative;
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
}
.drop-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.6);
  z-index: 9999;
  display: flex;
  align-items: center;
  justify-content: center;
}

.drop-overlay-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  color: white;
}

.drop-overlay-icon {
  margin-bottom: 16px;
  animation: bounce 1s ease infinite;
}

@keyframes bounce {
  0%,
  100% {
    transform: translateY(0);
  }
  50% {
    transform: translateY(-10px);
  }
}

.drop-overlay-text {
  font-size: 24px;
  font-weight: 600;
}

.drop-zone {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  border: 2px dashed var(--n-border-color);
  border-radius: 12px;
  cursor: pointer;
  transition: all 0.2s ease;
  min-height: 300px;
}

.drop-zone:hover {
  border-color: var(--n-primary-color);
  background: var(--n-color-hover);
}

.drop-icon {
  color: var(--n-text-color-3);
  margin-bottom: 16px;
}

.drop-text {
  margin: 0;
  font-size: 18px;
  font-weight: 500;
}

.drop-hint {
  margin: 8px 0 0;
  font-size: 14px;
  color: var(--n-text-color-3);
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
