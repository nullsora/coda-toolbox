<script setup lang="ts">
import { ref } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { RemoveOutline, SquareOutline, CloseOutline } from '@vicons/ionicons5'

const appWindow = getCurrentWindow()

const isMaximized = ref(false)

// 初始化时检查窗口状态
appWindow.isMaximized().then((maximized) => {
  isMaximized.value = maximized
})

// 监听窗口大小变化
appWindow.onResized(async () => {
  isMaximized.value = await appWindow.isMaximized()
})

async function handleMinimize() {
  await appWindow.minimize()
}

async function handleMaximize() {
  await appWindow.toggleMaximize()
}

async function handleClose() {
  await appWindow.close()
}
</script>

<template>
  <NFlex justify="space-between" class="top-bar" data-tauri-drag-region>
    <div class="title-section" data-tauri-drag-region>
      <NH4 prefix="bar" style="margin: 0">
        <NText>Coda Toolbox</NText>
      </NH4>
    </div>

    <div class="window-controls">
      <NButtonGroup size="small">
        <NButton tertiary round @click="handleMinimize">
          <template #icon>
            <NIcon :size="18"><RemoveOutline /></NIcon>
          </template>
        </NButton>
        <NButton tertiary round @click="handleMaximize">
          <template #icon>
            <NIcon :size="14"><SquareOutline /></NIcon>
          </template>
        </NButton>
        <NButton type="error" tertiary round @click="handleClose">
          <template #icon>
            <NIcon :size="18"><CloseOutline /></NIcon>
          </template>
        </NButton>
      </NButtonGroup>
    </div>
  </NFlex>
</template>

<style scoped>
.top-bar {
  padding: 0.5rem;
  box-sizing: border-box;
  user-select: none;
  -webkit-app-region: drag;
}

.title-section {
  display: flex;
  align-items: center;
  gap: 8px;
}

.window-controls {
  -webkit-app-region: no-drag;
}
</style>
