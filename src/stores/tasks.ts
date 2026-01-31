/**
 * 任务队列 Store
 */

import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import type { TranscodeTask, TaskStatus, TaskPriority } from '@/types'

export const useTasksStore = defineStore('tasks', () => {
  // State
  const tasks = ref<TranscodeTask[]>([])
  const selectedTaskId = ref<string | null>(null)

  // Getters
  const pendingTasks = computed(() => tasks.value.filter((t) => t.status === 'pending'))

  const runningTasks = computed(() => tasks.value.filter((t) => t.status === 'running'))

  const completedTasks = computed(() => tasks.value.filter((t) => t.status === 'completed'))

  const failedTasks = computed(() => tasks.value.filter((t) => t.status === 'failed'))

  const selectedTask = computed(() => tasks.value.find((t) => t.id === selectedTaskId.value))

  const totalProgress = computed(() => {
    if (tasks.value.length === 0) return 0
    const total = tasks.value.reduce((sum, t) => sum + t.progress, 0)
    return Math.round(total / tasks.value.length)
  })

  // Actions
  function addTask(task: Omit<TranscodeTask, 'id' | 'createdAt' | 'status' | 'progress'>) {
    const newTask: TranscodeTask = {
      ...task,
      id: crypto.randomUUID(),
      status: 'pending',
      progress: 0,
      createdAt: Date.now()
    }
    tasks.value.push(newTask)
    return newTask.id
  }

  function removeTask(taskId: string) {
    const index = tasks.value.findIndex((t) => t.id === taskId)
    if (index > -1) {
      tasks.value.splice(index, 1)
    }
    if (selectedTaskId.value === taskId) {
      selectedTaskId.value = null
    }
  }

  function updateTask(taskId: string, updates: Partial<TranscodeTask>) {
    const task = tasks.value.find((t) => t.id === taskId)
    if (task) {
      Object.assign(task, updates)
    }
  }

  function setTaskStatus(taskId: string, status: TaskStatus) {
    const task = tasks.value.find((t) => t.id === taskId)
    if (task) {
      task.status = status
      if (status === 'running' && !task.startedAt) {
        task.startedAt = Date.now()
      }
      if (status === 'completed' || status === 'failed') {
        task.completedAt = Date.now()
      }
    }
  }

  function setTaskProgress(taskId: string, progress: number, speed?: string, eta?: number, outputSize?: number) {
    const task = tasks.value.find((t) => t.id === taskId)
    if (task) {
      task.progress = Math.min(100, Math.max(0, progress))
      if (speed !== undefined) task.speed = speed
      if (eta !== undefined) task.eta = eta
      if (outputSize !== undefined) task.outputSize = outputSize
    }
  }

  function setTaskPriority(taskId: string, priority: TaskPriority) {
    const task = tasks.value.find((t) => t.id === taskId)
    if (task) {
      task.priority = priority
    }
  }

  function selectTask(taskId: string | null) {
    selectedTaskId.value = taskId
  }

  function clearCompletedTasks() {
    tasks.value = tasks.value.filter((t) => t.status !== 'completed')
  }

  function clearAllTasks() {
    tasks.value = []
    selectedTaskId.value = null
  }

  function reorderTasks(fromIndex: number, toIndex: number) {
    const [removed] = tasks.value.splice(fromIndex, 1)
    tasks.value.splice(toIndex, 0, removed)
  }

  return {
    // State
    tasks,
    selectedTaskId,
    // Getters
    pendingTasks,
    runningTasks,
    completedTasks,
    failedTasks,
    selectedTask,
    totalProgress,
    // Actions
    addTask,
    removeTask,
    updateTask,
    setTaskStatus,
    setTaskProgress,
    setTaskPriority,
    selectTask,
    clearCompletedTasks,
    clearAllTasks,
    reorderTasks
  }
})
