<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { darkTheme, zhCN, dateZhCN, type GlobalThemeOverrides } from 'naive-ui'
import { useSettingsStore, useFFmpegStore, useTranscodeStore } from '@/stores'
import AppLayout from '@/layouts/AppLayout.vue'
import UpdateChecker from '@/components/UpdateChecker.vue'

const settingsStore = useSettingsStore()
const ffmpegStore = useFFmpegStore()
const transcodeStore = useTranscodeStore()

const naiveTheme = computed(() => {
  const theme = settingsStore.theme
  if (theme === 'dark') return darkTheme
  if (theme === 'light') return null
  // system
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? darkTheme : null
})

// Indigo 主题色调整
const themeOverrides = computed<GlobalThemeOverrides>(() => ({
  common: {
    primaryColor: '#6366f1',
    primaryColorHover: '#818cf8',
    primaryColorPressed: '#4f46e5',
    primaryColorSuppl: '#a5b4fc'
  }
}))

onMounted(async () => {
  // 加载设置
  await settingsStore.loadSettings()
  // 加载预设
  await transcodeStore.loadPresets()
  // 检测系统 FFmpeg
  await ffmpegStore.detectSystemFFmpeg()
})
</script>

<template>
  <NConfigProvider
    :theme="naiveTheme"
    :theme-overrides="themeOverrides"
    :locale="zhCN"
    :date-locale="dateZhCN"
  >
    <NMessageProvider placement="bottom">
      <NDialogProvider>
        <NNotificationProvider placement="bottom-right">
          <NLoadingBarProvider>
            <UpdateChecker>
              <AppLayout />
            </UpdateChecker>
          </NLoadingBarProvider>
        </NNotificationProvider>
      </NDialogProvider>
    </NMessageProvider>
  </NConfigProvider>
</template>

<style>
html,
body,
#app {
  margin: 0;
  padding: 0;
  width: 100%;
  height: 100%;
  font-family:
    -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif;
}

body {
  user-select: none;
}
</style>
