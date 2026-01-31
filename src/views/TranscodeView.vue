<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useMessage } from 'naive-ui'
import { useRouter } from 'vue-router'
import { useFilesStore, useTranscodeStore, useTasksStore, useFFmpegStore } from '@/stores'
import FileDisplay from '@/components/FileDisplay.vue'
import {
  OutputFormatCard,
  VideoSettingsCard,
  VideoFiltersCard,
  AudioSettingsCard
} from '@/components/transcode'
import type { OutputConfig } from '@/stores/transcode'
import type { VideoEncodingOptions, AudioEncodingOptions } from '@/types/task'
import {
  CodeOutline,
  SaveOutline,
  FolderOpenOutline,
  CopyOutline,
  DownloadOutline,
  TrashOutline
} from '@vicons/ionicons5'

const filesStore = useFilesStore()
const transcodeStore = useTranscodeStore()
const tasksStore = useTasksStore()
const ffmpegStore = useFFmpegStore()
const router = useRouter()
const message = useMessage()

// 命令预览相关
const showCommandPreview = ref(false)
const commandPreview = ref('')
const isLoadingPreview = ref(false)

// 预设管理
const showSavePresetModal = ref(false)
const newPresetName = ref('')
const newPresetDescription = ref('')
const isSavingPreset = ref(false)

/** 构建 Rust 端的 TranscodeConfig 结构 */
function buildRustTranscodeConfig(): {
  outputConfig: OutputConfig
  videoOptions: VideoEncodingOptions
  audioOptions: AudioEncodingOptions
} {
  return {
    outputConfig: { ...transcodeStore.outputConfig },
    videoOptions: { ...transcodeStore.videoOptions },
    audioOptions: { ...transcodeStore.audioOptions }
  }
}

/** 显示命令预览 */
async function handleShowPreview() {
  if (filesStore.selectedFiles.length === 0) return

  isLoadingPreview.value = true
  try {
    const inputPath = filesStore.selectedFiles[0].path
    const config = buildRustTranscodeConfig()

    const preview = await invoke<string>('generate_command_preview', {
      ffmpegPath: ffmpegStore.config.ffmpegPath,
      inputPath,
      config
    })

    commandPreview.value = preview
    showCommandPreview.value = true
  } catch (error) {
    console.error('生成命令预览失败:', error)
    message.error(`生成命令预览失败: ${error}`)
  } finally {
    isLoadingPreview.value = false
  }
}

/** 添加任务到队列 */
function addTasksToQueue(): string[] {
  const taskIds: string[] = []
  const config = transcodeStore.getConfig()

  for (const file of filesStore.selectedFiles) {
    const outputPath = transcodeStore.generateOutputPath(file.path)
    const taskId = tasksStore.addTask({
      name: file.name,
      inputPath: file.path,
      outputPath,
      format: config.outputConfig.format,
      videoOptions: { ...config.videoOptions },
      audioOptions: { ...config.audioOptions },
      priority: 'normal'
    })
    taskIds.push(taskId)
  }

  return taskIds
}

/** 添加到队列 */
function handleAddToQueue() {
  if (!filesStore.hasFiles) return

  const taskIds = addTasksToQueue()
  message.success(`已添加 ${taskIds.length} 个任务到队列`)

  // 清空文件列表
  filesStore.clearFiles()

  // 跳转到队列页面
  router.push('/queue')
}

/** 添加并开始压制 */
async function handleAddAndStart() {
  if (!filesStore.hasFiles) return

  if (!ffmpegStore.isReady) {
    message.error('FFmpeg 未就绪，请先在设置中配置 FFmpeg 路径')
    return
  }

  const taskIds = addTasksToQueue()
  message.success(`已添加 ${taskIds.length} 个任务到队列，开始执行...`)

  // 清空文件列表
  filesStore.clearFiles()

  // 跳转到队列页面，携带自动开始参数
  router.push({ path: '/queue', query: { autoStart: 'true' } })
}

// ============================================================================
// 预设管理
// ============================================================================

/** 保存当前配置为预设 */
async function handleSavePreset() {
  if (!newPresetName.value.trim()) {
    message.warning('请输入预设名称')
    return
  }

  isSavingPreset.value = true
  try {
    await transcodeStore.saveAsPreset(newPresetName.value.trim(), newPresetDescription.value.trim() || undefined)
    message.success('预设保存成功')
    showSavePresetModal.value = false
    newPresetName.value = ''
    newPresetDescription.value = ''
  } catch (error) {
    message.error(`保存预设失败: ${error}`)
  } finally {
    isSavingPreset.value = false
  }
}

/** 加载预设 */
function handleLoadPreset(presetId: string) {
  transcodeStore.applyPreset(presetId)
  message.success('预设已加载')
}

/** 删除预设 */
async function handleDeletePreset(presetId: string) {
  try {
    await transcodeStore.deletePreset(presetId)
    message.success('预设已删除')
  } catch (error) {
    message.error(`删除预设失败: ${error}`)
  }
}

/** 导出预设到剪贴板 */
async function handleExportPreset(presetId: string) {
  try {
    await transcodeStore.exportPreset(presetId)
    message.success('预设已复制到剪贴板')
  } catch (error) {
    message.error(`导出预设失败: ${error}`)
  }
}

/** 从剪贴板导入预设 */
async function handleImportPreset() {
  try {
    const preset = await transcodeStore.importPresetFromClipboard()
    message.success(`预设 "${preset.name}" 导入成功`)
  } catch (error) {
    message.error(`导入预设失败: ${error}`)
  }
}

/** 打开预设文件夹 */
async function handleOpenPresetsFolder() {
  try {
    await transcodeStore.openPresetsFolder()
  } catch (error) {
    message.error(`打开预设文件夹失败: ${error}`)
  }
}
</script>

<template>
  <div class="transcode-view">
    <!-- 文件展示区域 -->
    <FileDisplay />

    <NScrollbar class="settings-scroll">
      <NGrid
        cols="1 m:2"
        :x-gap="12"
        :y-gap="12"
        responsive="screen"
        item-responsive
        class="settings-grid"
      >
        <NGi>
          <NFlex :gap="12" vertical>
            <VideoSettingsCard />
            <AudioSettingsCard />
          </NFlex>
        </NGi>

        <NGi>
          <NFlex :gap="12" vertical>
            <OutputFormatCard />
            <VideoFiltersCard />

            <!-- 预设管理卡片 -->
            <NCard title="预设管理" size="small">
              <NFlex vertical :gap="12">
                <!-- 当前预设列表 -->
                <div v-if="transcodeStore.presets.length > 0">
                  <NText depth="3" style="font-size: 12px; margin-bottom: 8px; display: block">已保存的预设</NText>
                  <NFlex vertical :gap="8">
                    <div
                      v-for="preset in transcodeStore.presets"
                      :key="preset.id"
                      class="preset-item"
                    >
                      <div class="preset-info">
                        <NText strong>{{ preset.name }}</NText>
                        <NText v-if="preset.description" depth="3" style="font-size: 12px">
                          {{ preset.description }}
                        </NText>
                      </div>
                      <NFlex :gap="4">
                        <NButton size="tiny" @click="handleLoadPreset(preset.id)">
                          加载
                        </NButton>
                        <NButton size="tiny" quaternary @click="handleExportPreset(preset.id)">
                          <template #icon><NIcon size="14"><CopyOutline /></NIcon></template>
                        </NButton>
                        <NButton size="tiny" quaternary @click="handleDeletePreset(preset.id)">
                          <template #icon><NIcon size="14"><TrashOutline /></NIcon></template>
                        </NButton>
                      </NFlex>
                    </div>
                  </NFlex>
                </div>

                <NEmpty v-else description="暂无保存的预设" size="small" />

                <!-- 预设操作按钮 -->
                <NFlex :gap="8">
                  <NButton size="small" @click="showSavePresetModal = true">
                    <template #icon><NIcon><SaveOutline /></NIcon></template>
                    保存当前配置
                  </NButton>
                  <NButton size="small" @click="handleImportPreset">
                    <template #icon><NIcon><DownloadOutline /></NIcon></template>
                    从剪贴板导入
                  </NButton>
                  <NButton size="small" quaternary @click="handleOpenPresetsFolder">
                    <template #icon><NIcon><FolderOpenOutline /></NIcon></template>
                  </NButton>
                </NFlex>
              </NFlex>
            </NCard>
          </NFlex>
        </NGi>
      </NGrid>
    </NScrollbar>

    <!-- 底部按钮 -->
    <NFlex justify="between" class="action-buttons" :gap="12">
      <NButton
        size="large"
        :disabled="!filesStore.hasFiles"
        @click="handleShowPreview"
        :loading="isLoadingPreview"
      >
        <template #icon>
          <NIcon><CodeOutline /></NIcon>
        </template>
        预览命令
      </NButton>
      <NButton
        size="large"
        :disabled="!filesStore.hasFiles"
        style="flex: 1"
        @click="handleAddToQueue"
      >
        添加到队列
      </NButton>
      <NButton
        type="primary"
        size="large"
        :disabled="!filesStore.hasFiles"
        style="flex: 1"
        @click="handleAddAndStart"
      >
        添加到队列并压制
      </NButton>
    </NFlex>

    <!-- 命令预览对话框 -->
    <NModal v-model:show="showCommandPreview" preset="dialog" title="FFmpeg 命令预览">
      <NCode :code="commandPreview" language="bash" word-wrap />
      <template #action>
        <NButton @click="showCommandPreview = false">关闭</NButton>
      </template>
    </NModal>

    <!-- 保存预设对话框 -->
    <NModal v-model:show="showSavePresetModal" preset="dialog" title="保存预设">
      <NFlex vertical :gap="16">
        <NFormItem label="预设名称" required>
          <NInput v-model:value="newPresetName" placeholder="输入预设名称" />
        </NFormItem>
        <NFormItem label="描述（可选）">
          <NInput v-model:value="newPresetDescription" type="textarea" placeholder="输入预设描述" :rows="2" />
        </NFormItem>
      </NFlex>
      <template #action>
        <NFlex :gap="8">
          <NButton @click="showSavePresetModal = false">取消</NButton>
          <NButton type="primary" :loading="isSavingPreset" @click="handleSavePreset">保存</NButton>
        </NFlex>
      </template>
    </NModal>
  </div>
</template>

<style scoped>
.transcode-view {
  display: flex;
  flex-direction: column;
  gap: 12px;
  height: 100%;
  overflow: hidden;
}

.settings-scroll {
  flex: 1;
  overflow: auto;
}

.settings-grid {
  padding-right: 8px;
}

.action-buttons {
  display: flex;
  flex-wrap: nowrap;
}

.action-buttons :deep(.n-space-item) {
  flex: 1;
}

.preset-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 12px;
  background: var(--n-color-target);
  border-radius: 6px;
  border: 1px solid var(--n-border-color);
}

.preset-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
  flex: 1;
  min-width: 0;
}
</style>
