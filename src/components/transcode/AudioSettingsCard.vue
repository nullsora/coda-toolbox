<script setup lang="ts">
import { computed } from 'vue'
import { useTranscodeStore } from '@/stores'
import {
  audioEncoderOptions,
  sampleRateOptions,
  channelOptions
} from '@/constants/transcodeOptions'
import { InformationCircleOutline } from '@vicons/ionicons5'

const transcodeStore = useTranscodeStore()

// 响度均衡预设
const loudnormPresets = [
  { label: '流媒体', value: 'streaming', lufs: -14, lra: 11, tp: -1 },
  { label: '广播电视 (EBU R128)', value: 'broadcast', lufs: -23, lra: 7, tp: -1 },
  { label: '电影 (ATSC A/85)', value: 'film', lufs: -24, lra: 7, tp: -2 },
  { label: '播客', value: 'podcast', lufs: -16, lra: 8, tp: -1 },
  { label: '自定义', value: 'custom', lufs: -14, lra: 7, tp: -2 }
]

const selectedPreset = computed({
  get: () => {
    if (!transcodeStore.audioOptions.loudnorm) return 'custom'
    const { targetLufs, loudnessRange, truePeak } = transcodeStore.audioOptions.loudnorm
    const preset = loudnormPresets.find(
      (p) => p.lufs === targetLufs && p.lra === loudnessRange && p.tp === truePeak
    )
    return preset?.value || 'custom'
  },
  set: (value: string) => {
    const preset = loudnormPresets.find((p) => p.value === value)
    if (preset && transcodeStore.audioOptions.loudnorm) {
      transcodeStore.audioOptions.loudnorm.targetLufs = preset.lufs
      transcodeStore.audioOptions.loudnorm.loudnessRange = preset.lra
      transcodeStore.audioOptions.loudnorm.truePeak = preset.tp
    }
  }
})

const presetOptions = loudnormPresets.map((p) => ({ label: p.label, value: p.value }))
</script>

<template>
  <NCard title="音频设置" size="small">
    <NForm label-placement="left" label-width="100" :disabled="transcodeStore.isAudioCopy">
      <NFormItem label="编码器">
        <NSelect
          v-model:value="transcodeStore.audioOptions.encoder"
          :options="audioEncoderOptions"
          :disabled="false"
        />
      </NFormItem>

      <template v-if="!transcodeStore.isAudioCopy">
        <NFormItem label="码率">
          <NInputNumber
            v-model:value="transcodeStore.audioOptions.bitrate"
            :min="32"
            :max="512"
            style="width: 100%"
          >
            <template #suffix>kbps</template>
          </NInputNumber>
        </NFormItem>

        <NFormItem label="采样率">
          <NSelect
            v-model:value="transcodeStore.audioOptions.sampleRate"
            :options="sampleRateOptions"
          />
        </NFormItem>

        <NFormItem label="声道">
          <NSelect v-model:value="transcodeStore.audioOptions.channels" :options="channelOptions" />
        </NFormItem>

        <!-- 响度均衡 -->
        <NDivider style="margin: 12px 0">
          <NText depth="3" style="font-size: 12px">响度均衡 (Loudnorm)</NText>
        </NDivider>

        <NFormItem label="启用">
          <NSwitch v-model:value="transcodeStore.audioOptions.loudnorm!.enabled" />
          <NTooltip>
            <template #trigger>
              <NIcon style="margin-left: 8px; cursor: help"><InformationCircleOutline /></NIcon>
            </template>
            响度均衡可统一音频响度，常用于广播和流媒体平台
          </NTooltip>
        </NFormItem>

        <template v-if="transcodeStore.audioOptions.loudnorm?.enabled">
          <NFormItem label="预设">
            <NSelect v-model:value="selectedPreset" :options="presetOptions" />
          </NFormItem>

          <NFormItem label="目标响度">
            <NSlider
              v-model:value="transcodeStore.audioOptions.loudnorm!.targetLufs"
              :min="-70"
              :max="-5"
              :step="0.1"
            />
            <NInputNumber
              v-model:value="transcodeStore.audioOptions.loudnorm!.targetLufs"
              :min="-70"
              :max="-5"
              :step="0.1"
              size="small"
              style="width: 150px; margin-left: 12px"
            />
          </NFormItem>

          <NFormItem label="响度范围">
            <NSlider
              v-model:value="transcodeStore.audioOptions.loudnorm!.loudnessRange"
              :min="1"
              :max="50"
              :step="0.1"
            />
            <NInputNumber
              v-model:value="transcodeStore.audioOptions.loudnorm!.loudnessRange"
              :min="1"
              :max="50"
              :step="0.1"
              size="small"
              style="width: 150px; margin-left: 12px"
            />
          </NFormItem>

          <NFormItem label="真实峰值">
            <NSlider
              v-model:value="transcodeStore.audioOptions.loudnorm!.truePeak"
              :min="-9"
              :max="0"
              :step="0.1"
            />
            <NInputNumber
              v-model:value="transcodeStore.audioOptions.loudnorm!.truePeak"
              :min="-9"
              :max="0"
              :step="0.1"
              size="small"
              style="width: 150px; margin-left: 12px"
            />
          </NFormItem>

          <NAlert type="info" :bordered="false" style="margin-top: 8px">
            <template #header>推荐值参考</template>
            <NText depth="3" style="font-size: 12px">
              <ul style="margin: 0; padding-left: 16px">
                <li><b>流媒体平台</b>: -14 LUFS, 11 LU, -1 dBTP</li>
                <li><b>广播电视</b>: -23 LUFS, 7 LU, -1 dBTP</li>
                <li><b>电影</b>: -24 LUFS, 7 LU, -2 dBTP</li>
                <li><b>播客</b>: -16 LUFS, 8 LU, -1 dBTP</li>
              </ul>
            </NText>
          </NAlert>
        </template>
      </template>
    </NForm>
  </NCard>
</template>
