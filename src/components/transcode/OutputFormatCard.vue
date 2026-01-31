<script setup lang="ts">
import { useTranscodeStore } from '@/stores'
import { formatOptions } from '@/constants/transcodeOptions'
import { open } from '@tauri-apps/plugin-dialog'
import { FolderOpenOutline } from '@vicons/ionicons5'

const transcodeStore = useTranscodeStore()

/** 选择输出目录 */
async function selectOutputDir() {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
      title: '选择输出目录'
    })
    if (selected && typeof selected === 'string') {
      transcodeStore.outputConfig.outputDir = selected
    }
  } catch (error) {
    console.error('选择目录失败:', error)
  }
}
</script>

<template>
  <NCard title="视频输出" size="small">
    <NGrid :cols="2" :x-gap="16" :y-gap="12">
      <!-- 输出格式 -->
      <NGi>
        <NFormItem label="输出格式" label-placement="left" :show-feedback="false">
          <NSelect v-model:value="transcodeStore.outputConfig.format" :options="formatOptions" />
        </NFormItem>
      </NGi>

      <!-- 文件后缀 -->
      <NGi>
        <NFormItem label="文件后缀" label-placement="left" :show-feedback="false">
          <NInput
            v-model:value="transcodeStore.outputConfig.suffix"
            placeholder="如 _converted"
            clearable
          />
        </NFormItem>
      </NGi>

      <!-- 输出目录 -->
      <NGi :span="2">
        <NFormItem label="输出位置" label-placement="left" :show-feedback="false">
          <NInputGroup>
            <NInput
              v-model:value="transcodeStore.outputConfig.outputDir"
              placeholder="默认与源文件相同目录"
              clearable
            />
            <NButton @click="selectOutputDir">
              <template #icon>
                <NIcon><FolderOpenOutline /></NIcon>
              </template>
            </NButton>
          </NInputGroup>
        </NFormItem>
      </NGi>

      <!-- 添加时间戳 -->
      <NGi :span="2">
        <NFormItem label="添加时间戳" label-placement="left" :show-feedback="false">
          <NSwitch v-model:value="transcodeStore.outputConfig.useTimestamp" />
          <NText depth="3" style="margin-left: 12px; font-size: 12px">
            在文件名末尾添加时间戳避免覆盖
          </NText>
        </NFormItem>
      </NGi>
    </NGrid>
  </NCard>
</template>
