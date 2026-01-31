<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { relaunch } from '@tauri-apps/plugin-process'
import { useSettingsStore, useFFmpegStore, useUpdaterStore } from '@/stores'
import type { ThemeMode } from '@/types'
import { FolderOpenOutline, RefreshOutline, DownloadOutline, RocketOutline } from '@vicons/ionicons5'
import { useRoute } from 'vue-router'

const settingsStore = useSettingsStore()
const ffmpegStore = useFFmpegStore()
const updaterStore = useUpdaterStore()
const route = useRoute()

const useSystemFFmpeg = ref(true)
const customFFmpegPath = ref('')
const customFFprobePath = ref('')
const activeTab = ref('ffmpeg')

const themeOptions = [
  { label: '跟随系统', value: 'system' },
  { label: '浅色', value: 'light' },
  { label: '深色', value: 'dark' }
]

function handleThemeChange(value: ThemeMode) {
  settingsStore.setTheme(value)
}

async function detectFFmpeg() {
  await ffmpegStore.detectSystemFFmpeg()
}

async function applyCustomPath() {
  if (customFFmpegPath.value) {
    await ffmpegStore.setCustomPath(customFFmpegPath.value, customFFprobePath.value)
  }
}

async function selectFFmpegPath() {
  const selected = await open({
    multiple: false,
    filters: [{ name: '可执行文件', extensions: ['exe', ''] }]
  })
  if (selected) {
    customFFmpegPath.value = selected as string
  }
}

async function selectFFprobePath() {
  const selected = await open({
    multiple: false,
    filters: [{ name: '可执行文件', extensions: ['exe', ''] }]
  })
  if (selected) {
    customFFprobePath.value = selected as string
  }
}

function handleUseSystemChange(value: boolean) {
  useSystemFFmpeg.value = value
  if (value) {
    detectFFmpeg()
  }
}

// 更新相关函数
async function checkForUpdates() {
  await updaterStore.checkForUpdates(false)
}

async function downloadUpdate() {
  try {
    await updaterStore.downloadAndInstall()
  } catch (e) {
    console.error('下载更新失败:', e)
  }
}

async function restartApp() {
  await relaunch()
}

function formatDate(timestamp: number | null): string {
  if (!timestamp) return '从未'
  return new Date(timestamp).toLocaleString('zh-CN')
}

onMounted(() => {
  // 如果 URL 参数指定了 update 标签页，自动切换
  if (route.query.tab === 'update') {
    activeTab.value = 'update'
  }
})
</script>

<template>
  <div class="settings-view">
    <NTabs v-model:value="activeTab" type="line" animated>
      <!-- FFmpeg 配置 -->
      <NTabPane name="ffmpeg" tab="FFmpeg">
        <NFlex vertical size="medium">
          <NAlert
            :type="ffmpegStore.isValid ? 'success' : 'warning'"
            :title="ffmpegStore.statusText"
            :bordered="false"
          />

          <NCard title="FFmpeg 来源" size="small" :bordered="false">
            <NForm label-placement="left" label-width="120">
              <NFormItem label="跟随系统">
                <NSwitch :value="useSystemFFmpeg" @update:value="handleUseSystemChange" />
              </NFormItem>
            </NForm>

            <template v-if="useSystemFFmpeg">
              <NButton :loading="ffmpegStore.isDetecting" @click="detectFFmpeg">
                重新检测系统 FFmpeg
              </NButton>
            </template>

            <template v-else>
              <NForm label-placement="left" label-width="100">
                <NFormItem label="FFmpeg">
                  <NFlex :wrap="false" style="width: 100%">
                    <NInput
                      v-model:value="customFFmpegPath"
                      placeholder="ffmpeg 可执行文件路径"
                      style="flex: 1"
                    />
                    <NButton @click="selectFFmpegPath">
                      <template #icon>
                        <NIcon><FolderOpenOutline /></NIcon>
                      </template>
                    </NButton>
                  </NFlex>
                </NFormItem>
                <NFormItem label="FFprobe">
                  <NFlex :wrap="false" style="width: 100%">
                    <NInput
                      v-model:value="customFFprobePath"
                      placeholder="ffprobe 可执行文件路径"
                      style="flex: 1"
                    />
                    <NButton @click="selectFFprobePath">
                      <template #icon>
                        <NIcon><FolderOpenOutline /></NIcon>
                      </template>
                    </NButton>
                  </NFlex>
                </NFormItem>
                <NFormItem label=" ">
                  <NButton type="primary" :disabled="!customFFmpegPath" @click="applyCustomPath">
                    应用
                  </NButton>
                </NFormItem>
              </NForm>
            </template>
          </NCard>
        </NFlex>
      </NTabPane>

      <!-- 界面设置 -->
      <NTabPane name="ui" tab="界面">
        <NForm label-placement="left" label-width="120">
          <NFormItem label="主题">
            <NSelect
              :value="settingsStore.theme"
              :options="themeOptions"
              style="width: 160px"
              @update:value="handleThemeChange"
            />
          </NFormItem>
        </NForm>
      </NTabPane>

      <!-- 队列设置 -->
      <NTabPane name="queue" tab="队列">
        <NForm label-placement="left" label-width="120">
          <NFormItem label="最大并发数">
            <NInputNumber
              :value="settingsStore.queueConfig.maxConcurrent"
              :min="1"
              :max="8"
              style="width: 120px"
              @update:value="
                (v: number | null) => settingsStore.updateQueueConfig({ maxConcurrent: v ?? 1 })
              "
            />
          </NFormItem>
          <NFormItem label="自动开始">
            <NSwitch
              :value="settingsStore.queueConfig.autoStart"
              @update:value="(v: boolean) => settingsStore.updateQueueConfig({ autoStart: v })"
            />
          </NFormItem>
        </NForm>
      </NTabPane>

      <!-- 更新设置 -->
      <NTabPane name="update" tab="更新">
        <NFlex vertical size="medium">
          <!-- 更新状态 -->
          <NAlert
            v-if="updaterStore.status === 'available'"
            type="info"
            :title="`发现新版本: ${updaterStore.updateVersion}`"
            :bordered="false"
          >
            <template v-if="updaterStore.updateNotes">
              <NText depth="3" style="white-space: pre-wrap">{{ updaterStore.updateNotes }}</NText>
            </template>
          </NAlert>

          <NAlert
            v-else-if="updaterStore.status === 'ready'"
            type="success"
            title="更新已下载完成"
            :bordered="false"
          >
            更新将在重启应用后生效。
          </NAlert>

          <NAlert
            v-else-if="updaterStore.status === 'error'"
            type="error"
            :title="updaterStore.error || '检查更新失败'"
            :bordered="false"
          />

          <NAlert
            v-else-if="updaterStore.status === 'idle'"
            type="default"
            title="当前已是最新版本"
            :bordered="false"
          />

          <!-- 下载进度 -->
          <NCard v-if="updaterStore.isDownloading" size="small" :bordered="false">
            <NFlex vertical :gap="8">
              <NText>正在下载更新...</NText>
              <NProgress :percentage="updaterStore.downloadProgress" type="line" :show-indicator="true" />
            </NFlex>
          </NCard>

          <!-- 操作按钮 -->
          <NFlex :gap="12">
            <NButton
              :loading="updaterStore.isChecking"
              :disabled="updaterStore.isDownloading"
              @click="checkForUpdates"
            >
              <template #icon>
                <NIcon><RefreshOutline /></NIcon>
              </template>
              检查更新
            </NButton>

            <NButton
              v-if="updaterStore.status === 'available'"
              type="primary"
              :loading="updaterStore.isDownloading"
              @click="downloadUpdate"
            >
              <template #icon>
                <NIcon><DownloadOutline /></NIcon>
              </template>
              下载更新
            </NButton>

            <NButton
              v-if="updaterStore.status === 'ready'"
              type="primary"
              @click="restartApp"
            >
              <template #icon>
                <NIcon><RocketOutline /></NIcon>
              </template>
              重启应用
            </NButton>
          </NFlex>

          <!-- 上次检查时间 -->
          <NText depth="3" style="font-size: 12px">
            上次检查: {{ formatDate(updaterStore.lastChecked) }}
          </NText>
        </NFlex>
      </NTabPane>
    </NTabs>
  </div>
</template>

<style scoped>
.settings-view {
  width: 100%;
}
</style>
