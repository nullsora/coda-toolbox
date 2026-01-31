<script setup lang="ts">
import { h, computed } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import type { MenuOption } from 'naive-ui'
import { NIcon } from 'naive-ui'
import {
  HomeOutline,
  FolderOpenOutline,
  InformationCircleOutline,
  VideocamOutline,
  ListOutline,
  SettingsOutline,
  CutOutline,
  FileTrayFullOutline,
  GitMergeOutline,
  MusicalNotesOutline
} from '@vicons/ionicons5'
import TopBar from '@/components/TopBar.vue'
import StatusFab from '@/components/StatusFab.vue'

const router = useRouter()
const route = useRoute()

const activeKey = computed(() => route.name as string)

function renderIcon(icon: typeof HomeOutline) {
  return () => h(NIcon, null, { default: () => h(icon) })
}

const menuOptions: MenuOption[] = [
  // 通用
  {
    type: 'group',
    label: '通用',
    key: 'general-group',
    children: [
      {
        label: '首页',
        key: 'Home',
        icon: renderIcon(HomeOutline)
      },
      {
        label: '设置',
        key: 'Settings',
        icon: renderIcon(SettingsOutline)
      }
    ]
  },
  // 转码工作流
  {
    type: 'group',
    label: '转码',
    key: 'transcode-group',
    children: [
      {
        label: '文件选择',
        key: 'FileSelect',
        icon: renderIcon(FolderOpenOutline)
      },
      {
        label: '媒体信息',
        key: 'MediaInfo',
        icon: renderIcon(InformationCircleOutline)
      },
      {
        label: '视频转码',
        key: 'Transcode',
        icon: renderIcon(VideocamOutline)
      },
      {
        label: '任务队列',
        key: 'Queue',
        icon: renderIcon(ListOutline)
      }
    ]
  },
  // 额外工具
  {
    type: 'group',
    label: '工具',
    key: 'tools-group',
    children: [
      {
        label: '视频抽取',
        key: 'Extract',
        icon: renderIcon(CutOutline)
      },
      {
        label: '视频混流',
        key: 'Mux',
        icon: renderIcon(FileTrayFullOutline)
      },
      {
        label: '视频拼接',
        key: 'Concat',
        icon: renderIcon(GitMergeOutline)
      },
      {
        label: '音频转码',
        key: 'AudioTranscode',
        icon: renderIcon(MusicalNotesOutline)
      }
    ]
  }
]

function handleMenuSelect(key: string) {
  router.push({ name: key })
}
</script>

<template>
  <NLayout>
    <div class="app-layout">
      <TopBar />
      <NLayout has-sider class="main-layout">
        <NLayoutSider bordered :width="180">
          <NMenu :value="activeKey" :options="menuOptions" @update:value="handleMenuSelect" />
        </NLayoutSider>

        <NLayoutContent :native-scrollbar="false" content-style="padding: 16px;">
          <RouterView v-slot="{ Component }">
            <Transition name="fade" mode="out-in">
              <component :is="Component" />
            </Transition>
          </RouterView>
        </NLayoutContent>
      </NLayout>
    </div>
    <StatusFab />
  </NLayout>
</template>

<style scoped>
.app-layout {
  height: 100vh;
  display: flex;
  flex-direction: column;
}

.main-layout {
  flex: 1;
  overflow: hidden;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.15s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
