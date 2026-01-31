<script setup lang="ts">
import { useTranscodeStore } from '@/stores'
import {
  scaleAlgorithmOptions,
  colorSpaceOptions,
  colorTransferOptions,
  deinterlaceModeOptions
} from '@/constants/transcodeOptions'

const transcodeStore = useTranscodeStore()
</script>

<template>
  <NCard v-if="!transcodeStore.isVideoCopy" title="视频滤镜" size="small">
    <NCollapse>
      <!-- 缩放滤镜 -->
      <NCollapseItem title="缩放" name="scale">
        <template #header-extra>
          <NSwitch
            v-model:value="transcodeStore.videoOptions.filters.scale!.enabled"
            size="small"
            @click.stop
          />
        </template>
        <NForm
          label-placement="left"
          label-width="80"
          :disabled="!transcodeStore.videoOptions.filters.scale!.enabled"
        >
          <NFormItem label="宽度">
            <NInputNumber
              v-model:value="transcodeStore.videoOptions.filters.scale!.width"
              :min="-1"
              placeholder="-1 自动"
              style="width: 100%"
            />
          </NFormItem>
          <NFormItem label="高度">
            <NInputNumber
              v-model:value="transcodeStore.videoOptions.filters.scale!.height"
              :min="-1"
              placeholder="-1 自动"
              style="width: 100%"
            />
          </NFormItem>
          <NFormItem label="算法">
            <NSelect
              v-model:value="transcodeStore.videoOptions.filters.scale!.algorithm"
              :options="scaleAlgorithmOptions"
            />
          </NFormItem>
          <NFormItem label="保持比例">
            <NSwitch v-model:value="transcodeStore.videoOptions.filters.scale!.keepAspectRatio" />
          </NFormItem>
        </NForm>
      </NCollapseItem>

      <!-- 帧率滤镜 -->
      <NCollapseItem title="帧率" name="fps">
        <template #header-extra>
          <NSwitch
            v-model:value="transcodeStore.videoOptions.filters.fps!.enabled"
            size="small"
            @click.stop
          />
        </template>
        <NForm
          label-placement="left"
          label-width="80"
          :disabled="!transcodeStore.videoOptions.filters.fps!.enabled"
        >
          <NFormItem label="目标帧率">
            <NInputNumber
              v-model:value="transcodeStore.videoOptions.filters.fps!.fps"
              :min="1"
              :max="240"
              style="width: 100%"
            >
              <template #suffix>fps</template>
            </NInputNumber>
          </NFormItem>
        </NForm>
      </NCollapseItem>

      <!-- 裁剪滤镜 -->
      <NCollapseItem title="裁剪" name="crop">
        <template #header-extra>
          <NSwitch
            v-model:value="transcodeStore.videoOptions.filters.crop!.enabled"
            size="small"
            @click.stop
          />
        </template>
        <NForm
          label-placement="left"
          label-width="80"
          :disabled="!transcodeStore.videoOptions.filters.crop!.enabled"
        >
          <NGrid :cols="2" :x-gap="12">
            <NFormItemGi label="宽度">
              <NInputNumber
                v-model:value="transcodeStore.videoOptions.filters.crop!.width"
                :min="1"
              />
            </NFormItemGi>
            <NFormItemGi label="高度">
              <NInputNumber
                v-model:value="transcodeStore.videoOptions.filters.crop!.height"
                :min="1"
              />
            </NFormItemGi>
            <NFormItemGi label="X 偏移">
              <NInputNumber v-model:value="transcodeStore.videoOptions.filters.crop!.x" :min="0" />
            </NFormItemGi>
            <NFormItemGi label="Y 偏移">
              <NInputNumber v-model:value="transcodeStore.videoOptions.filters.crop!.y" :min="0" />
            </NFormItemGi>
          </NGrid>
        </NForm>
      </NCollapseItem>

      <!-- 色彩空间转换 -->
      <NCollapseItem title="色彩空间" name="colorspace">
        <template #header-extra>
          <NSwitch
            v-model:value="transcodeStore.videoOptions.filters.colorSpace!.enabled"
            size="small"
            @click.stop
          />
        </template>
        <NForm
          label-placement="left"
          label-width="80"
          :disabled="!transcodeStore.videoOptions.filters.colorSpace!.enabled"
        >
          <NFormItem label="色彩空间">
            <NSelect
              v-model:value="transcodeStore.videoOptions.filters.colorSpace!.colorSpace"
              :options="colorSpaceOptions"
            />
          </NFormItem>
          <NFormItem label="传输特性">
            <NSelect
              v-model:value="transcodeStore.videoOptions.filters.colorSpace!.colorTransfer"
              :options="colorTransferOptions"
            />
          </NFormItem>
        </NForm>
      </NCollapseItem>

      <!-- 去隔行 -->
      <NCollapseItem title="去隔行" name="deinterlace">
        <template #header-extra>
          <NSwitch
            v-model:value="transcodeStore.videoOptions.filters.deinterlace!.enabled"
            size="small"
            @click.stop
          />
        </template>
        <NForm
          label-placement="left"
          label-width="80"
          :disabled="!transcodeStore.videoOptions.filters.deinterlace!.enabled"
        >
          <NFormItem label="模式">
            <NSelect
              v-model:value="transcodeStore.videoOptions.filters.deinterlace!.mode"
              :options="deinterlaceModeOptions"
            />
          </NFormItem>
        </NForm>
      </NCollapseItem>
    </NCollapse>
  </NCard>
</template>
