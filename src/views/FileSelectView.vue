<script setup lang="ts">
import { ref } from 'vue'
import { FolderOpenOutline, TrashOutline } from '@vicons/ionicons5'
import { useFilesStore } from '@/stores'
import DropZone from '@/components/DropZone.vue'

const filesStore = useFilesStore()
const dragError = ref<string | null>(null)
const dropZoneRef = ref<InstanceType<typeof DropZone> | null>(null)

// 文件过滤器
const fileFilters = [
  {
    name: '视频文件',
    extensions: ['mp4', 'mkv', 'avi', 'mov', 'wmv', 'flv', 'webm', 'm4v', 'ts', 'mts', 'm2ts']
  },
  {
    name: '音频文件',
    extensions: ['mp3', 'wav', 'flac', 'aac', 'ogg', 'm4a', 'wma']
  },
  {
    name: '所有支持的格式',
    extensions: [
      'mp4',
      'mkv',
      'avi',
      'mov',
      'wmv',
      'flv',
      'webm',
      'm4v',
      'ts',
      'mts',
      'm2ts',
      'mp3',
      'wav',
      'flac',
      'aac',
      'ogg',
      'm4a',
      'wma'
    ]
  }
]

function handleFilesAdded(paths: string[]) {
  const success = filesStore.addFiles(paths)
  if (!success) {
    dragError.value = '所选文件类型不一致，请选择相同类型的文件'
    setTimeout(() => (dragError.value = null), 3000)
  }
}

function handleDropError(message: string) {
  dragError.value = message
  setTimeout(() => (dragError.value = null), 3000)
}

function handleRemoveFile(path: string) {
  filesStore.removeFile(path)
}

function handleClearFiles() {
  filesStore.clearFiles()
}

function handleSelectFiles() {
  dropZoneRef.value?.openFilePicker()
}
</script>

<template>
  <DropZone
    ref="dropZoneRef"
    :filters="fileFilters"
    message="拖放文件到此处"
    hint="或点击选择文件"
    :multiple="true"
    @files-added="handleFilesAdded"
    @error="handleDropError"
  >
    <div class="file-select-view">
      <!-- 错误提示 -->
      <Transition name="fade">
        <NAlert
          v-if="dragError"
          type="error"
          class="error-alert"
          closable
          @close="dragError = null"
        >
          {{ dragError }}
        </NAlert>
      </Transition>

      <!-- 空状态 - 选择文件区域 -->
      <div v-if="!filesStore.hasFiles" class="drop-zone" @click="handleSelectFiles">
        <NIcon :size="56" class="drop-icon">
          <FolderOpenOutline />
        </NIcon>
        <p class="drop-text">拖放文件到此处</p>
        <p class="drop-hint">或点击选择文件</p>
      </div>

      <!-- 已选文件列表 -->
      <template v-else>
        <div class="file-list-header">
          <span class="file-count">已选择 {{ filesStore.fileCount }} 个文件</span>
          <NFlex>
            <NButton size="small" @click="handleSelectFiles">
              <template #icon>
                <NIcon><FolderOpenOutline /></NIcon>
              </template>
              添加更多
            </NButton>
            <NButton size="small" @click="handleClearFiles">
              <template #icon>
                <NIcon><TrashOutline /></NIcon>
              </template>
              清空
            </NButton>
          </NFlex>
        </div>

        <NScrollbar class="file-list-scroll">
          <div class="file-list">
            <div v-for="file in filesStore.selectedFiles" :key="file.path" class="file-item">
              <div class="file-info">
                <span class="file-name">{{ file.name }}</span>
                <span class="file-path">{{ file.path }}</span>
              </div>
              <NButton quaternary circle size="small" @click="handleRemoveFile(file.path)">
                <template #icon>
                  <NIcon><TrashOutline /></NIcon>
                </template>
              </NButton>
            </div>
          </div>
        </NScrollbar>
      </template>
    </div>
  </DropZone>
</template>

<style scoped>
.file-select-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  position: relative;
}

.error-alert {
  margin-bottom: 12px;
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
  min-height: 500px;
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
  margin: 8px 0 16px;
  font-size: 14px;
  color: var(--n-text-color-3);
}

.file-list-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}

.file-count {
  font-weight: 500;
  font-size: 14px;
}

.file-list-scroll {
  flex: 1;
  max-height: calc(100vh - 280px);
}

.file-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.file-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 12px;
  background: var(--n-color-target);
  border-radius: 8px;
  border: 1px solid var(--n-border-color);
}

.file-info {
  flex: 1;
  min-width: 0;
}

.file-name {
  display: block;
  font-weight: 500;
  font-size: 14px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-path {
  display: block;
  font-size: 12px;
  color: var(--n-text-color-3);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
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
