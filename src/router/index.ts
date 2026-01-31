/**
 * Vue Router 配置
 */

import { createRouter, createWebHistory } from 'vue-router'
import type { RouteRecordRaw } from 'vue-router'

const routes: RouteRecordRaw[] = [
  {
    path: '/',
    name: 'Home',
    component: () => import('@/views/HomeView.vue'),
    meta: { title: '首页' }
  },
  {
    path: '/file-select',
    name: 'FileSelect',
    component: () => import('@/views/FileSelectView.vue'),
    meta: { title: '文件选择' }
  },
  {
    path: '/media-info',
    name: 'MediaInfo',
    component: () => import('@/views/MediaInfoView.vue'),
    meta: { title: '媒体信息' }
  },
  {
    path: '/transcode',
    name: 'Transcode',
    component: () => import('@/views/TranscodeView.vue'),
    meta: { title: '视频转码' }
  },
  {
    path: '/queue',
    name: 'Queue',
    component: () => import('@/views/QueueView.vue'),
    meta: { title: '任务队列' }
  },
  {
    path: '/settings',
    name: 'Settings',
    component: () => import('@/views/SettingsView.vue'),
    meta: { title: '设置' }
  },
  // 额外工具
  {
    path: '/extract',
    name: 'Extract',
    component: () => import('@/views/tools/ExtractView.vue'),
    meta: { title: '视频抽取' }
  },
  {
    path: '/mux',
    name: 'Mux',
    component: () => import('@/views/tools/MixView.vue'),
    meta: { title: '视频混流' }
  },
  {
    path: '/concat',
    name: 'Concat',
    component: () => import('@/views/tools/ConcatView.vue'),
    meta: { title: '视频拼接' }
  },
  {
    path: '/audio-transcode',
    name: 'AudioTranscode',
    component: () => import('@/views/tools/AudioTranscodeView.vue'),
    meta: { title: '音频转码' }
  }
]

const router = createRouter({
  history: createWebHistory(),
  routes
})

export default router
