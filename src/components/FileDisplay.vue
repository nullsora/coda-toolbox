<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { useFilesStore } from '@/stores'
import { DocumentOutline, FolderOpenOutline, ChevronForward } from '@vicons/ionicons5'

const router = useRouter()
const filesStore = useFilesStore()

const displayText = computed(() => {
  if (!filesStore.hasFiles) {
    return '点击选择文件'
  }
  const firstName = filesStore.firstFile?.name || ''
  if (filesStore.fileCount > 1) {
    return `${firstName} 等 ${filesStore.fileCount} 个文件`
  }
  return firstName
})

function goToFileSelect() {
  router.push({ name: 'FileSelect' })
}
</script>

<template>
  <NButton tertiary block class="file-display-btn" @click="goToFileSelect">
    <template #default>
      <div class="file-display-content">
        <NIcon :size="18" class="file-icon">
          <DocumentOutline v-if="filesStore.hasFiles" />
          <FolderOpenOutline v-else />
        </NIcon>
        <span class="file-display-text">{{ displayText }}</span>
        <NIcon :size="16" class="arrow-icon">
          <ChevronForward />
        </NIcon>
      </div>
    </template>
  </NButton>
</template>

<style scoped>
.file-display-btn {
  justify-content: flex-start;
  padding: 12px 16px;
  height: auto;
}

.file-display-btn :deep(.n-button__content) {
  width: 100%;
}

.file-display-content {
  display: flex;
  align-items: center;
  width: 100%;
  gap: 10px;
}

.file-icon {
  flex-shrink: 0;
}

.file-display-text {
  flex: 1;
  text-align: left;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  line-height: 1.5;
}

.arrow-icon {
  flex-shrink: 0;
  opacity: 0.5;
}
</style>
