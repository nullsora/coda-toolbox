<script setup lang="ts">
import { useTasksStore, useFFmpegStore } from '@/stores'
import { useRouter } from 'vue-router'
import { VideocamOutline, ListOutline, SettingsOutline } from '@vicons/ionicons5'

const router = useRouter()
const tasksStore = useTasksStore()
const ffmpegStore = useFFmpegStore()

function goToTranscode() {
  router.push({ name: 'Transcode' })
}

function goToQueue() {
  router.push({ name: 'Queue' })
}

function goToSettings() {
  router.push({ name: 'Settings' })
}
</script>

<template>
  <div class="home-view">
    <!-- 快捷操作 -->
    <NGrid :cols="3" :x-gap="16" :y-gap="16" class="quick-actions">
      <NGridItem>
        <NButton
          type="primary"
          block
          size="large"
          :disabled="!ffmpegStore.isValid"
          @click="goToTranscode"
        >
          <template #icon>
            <NIcon :size="20"><VideocamOutline /></NIcon>
          </template>
          新建转码任务
        </NButton>
      </NGridItem>
      <NGridItem>
        <NButton block size="large" @click="goToQueue">
          <template #icon>
            <NIcon :size="20"><ListOutline /></NIcon>
          </template>
          任务队列
        </NButton>
      </NGridItem>
      <NGridItem>
        <NButton block size="large" @click="goToSettings">
          <template #icon>
            <NIcon :size="20"><SettingsOutline /></NIcon>
          </template>
          设置
        </NButton>
      </NGridItem>
    </NGrid>

    <!-- 任务统计 -->
    <NCard title="任务概览" size="small" class="stats-card">
      <NGrid :cols="4" :x-gap="12">
        <NGridItem>
          <NStatistic label="等待中" :value="tasksStore.pendingTasks.length" />
        </NGridItem>
        <NGridItem>
          <NStatistic label="进行中" :value="tasksStore.runningTasks.length" />
        </NGridItem>
        <NGridItem>
          <NStatistic label="已完成" :value="tasksStore.completedTasks.length" />
        </NGridItem>
        <NGridItem>
          <NStatistic label="失败" :value="tasksStore.failedTasks.length" />
        </NGridItem>
      </NGrid>
    </NCard>

    <!-- 最近任务 -->
    <NCard title="最近任务" size="small" class="recent-card">
      <template #header-extra>
        <NButton text size="small" @click="goToQueue">查看全部</NButton>
      </template>
      <NEmpty v-if="tasksStore.tasks.length === 0" description="暂无任务" size="small" />
      <NList v-else size="small">
        <NListItem v-for="task in tasksStore.tasks.slice(0, 5)" :key="task.id">
          <NThing :title="task.name" content-style="margin-top: 4px;">
            <template #header-extra>
              <NTag :type="task.status === 'completed' ? 'success' : 'default'" size="small">
                {{ task.status }}
              </NTag>
            </template>
            <NProgress
              type="line"
              :percentage="task.progress"
              :height="4"
              :show-indicator="false"
            />
          </NThing>
        </NListItem>
      </NList>
    </NCard>
  </div>
</template>

<style scoped>
.home-view {
  display: flex;
  flex-direction: column;
  gap: 16px;
  width: 100%;
}

.quick-actions {
  margin-bottom: 8px;
}

.stats-card,
.recent-card {
  flex-shrink: 0;
}
</style>
