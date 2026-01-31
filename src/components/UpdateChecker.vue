<script setup lang="ts">
import { onMounted, h } from 'vue'
import { useNotification, NButton } from 'naive-ui'
import { useRouter } from 'vue-router'
import { useUpdaterStore } from '@/stores'

const updaterStore = useUpdaterStore()
const notification = useNotification()
const router = useRouter()

function showUpdateNotification() {
  notification.info({
    title: '发现新版本',
    content: `新版本 ${updaterStore.updateVersion} 已可用`,
    meta: updaterStore.updateNotes?.substring(0, 100) || undefined,
    duration: 10000,
    action: () =>
      h(
        NButton,
        {
          text: true,
          type: 'primary',
          onClick: () => {
            router.push({ name: 'Settings', query: { tab: 'update' } })
          }
        },
        { default: () => '查看更新' }
      )
  })
}

onMounted(async () => {
  // 延迟 2 秒后静默检查更新，避免阻塞启动
  setTimeout(async () => {
    const hasUpdate = await updaterStore.checkForUpdates(true)
    if (hasUpdate) {
      showUpdateNotification()
    }
  }, 2000)
})
</script>

<template>
  <!-- 这是一个无渲染组件，只用于逻辑 -->
  <slot />
</template>
