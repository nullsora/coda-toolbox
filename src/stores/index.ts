/**
 * Pinia Store 入口文件
 */

import { createPinia } from 'pinia'

const pinia = createPinia()

export default pinia

export * from './settings'
export * from './tasks'
export * from './ffmpeg'
export * from './files'
export * from './transcode'
export * from './tools'
export * from './updater'
