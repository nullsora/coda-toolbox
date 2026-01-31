<script setup lang="ts">
import { useTranscodeStore } from '@/stores'
import {
  videoEncoderOptions,
  presetOptions,
  rateControlOptions,
  pixelFormatOptions
} from '@/constants/transcodeOptions'

const transcodeStore = useTranscodeStore()
</script>

<template>
  <NCard title="视频设置" size="small">
    <NForm label-placement="left" label-width="100" :disabled="transcodeStore.isVideoCopy">
      <NFormItem label="编码器">
        <NSelect
          v-model:value="transcodeStore.videoOptions.encoder"
          :options="videoEncoderOptions"
          :disabled="false"
        />
      </NFormItem>

      <template v-if="!transcodeStore.isVideoCopy">
        <NFormItem label="编码预设">
          <NSelect v-model:value="transcodeStore.videoOptions.preset" :options="presetOptions" />
        </NFormItem>

        <NFormItem label="速率控制">
          <NSelect
            v-model:value="transcodeStore.videoOptions.rateControl"
            :options="rateControlOptions"
          />
        </NFormItem>

        <NFormItem v-if="transcodeStore.videoOptions.rateControl === 'crf'" label="CRF 质量">
          <NFlex vertical style="width: 100%">
            <NSlider
              v-model:value="transcodeStore.videoOptions.crf"
              :min="0"
              :max="51"
              :step="1"
              :marks="{ 0: '0', 18: '18', 23: '23', 28: '28', 51: '51' }"
            />
          </NFlex>
        </NFormItem>

        <template v-if="transcodeStore.showBitrateOptions">
          <NFormItem label="目标码率">
            <NInputNumber
              v-model:value="transcodeStore.videoOptions.bitrate"
              :min="100"
              :max="100000"
              style="width: 100%"
            >
              <template #suffix>kbps</template>
            </NInputNumber>
          </NFormItem>

          <NFormItem v-if="transcodeStore.videoOptions.rateControl === 'vbr'" label="最大码率">
            <NInputNumber
              v-model:value="transcodeStore.videoOptions.maxBitrate"
              :min="100"
              :max="200000"
              style="width: 100%"
            >
              <template #suffix>kbps</template>
            </NInputNumber>
          </NFormItem>
        </template>

        <NFormItem label="像素格式">
          <NSelect
            v-model:value="transcodeStore.videoOptions.pixelFormat"
            :options="pixelFormatOptions"
          />
        </NFormItem>
      </template>
    </NForm>
  </NCard>
</template>
