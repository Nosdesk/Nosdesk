<script setup lang="ts">
import { ref, onMounted, onUnmounted, computed } from 'vue'
import apiClient from '@nosdesk/core/apiClient'
import { useFluent } from 'fluent-vue'
import Icon from '@/components/common/Icon.vue'

const fluent = useFluent()

interface SystemInfo {
  version: string
  environment: string
  uptime_seconds: number
  uptime_formatted: string
}

interface UpdateInfo {
  update_available: boolean
  current_version: string
  latest_version: string | null
  release_url: string | null
}

const systemInfo = ref<SystemInfo>({
  version: '...',
  environment: '...',
  uptime_seconds: 0,
  uptime_formatted: '...'
})
const updateInfo = ref<UpdateInfo | null>(null)
const isLoading = ref(true)

// Track uptime locally for live updates
const localUptimeSeconds = ref(0)
let uptimeInterval: ReturnType<typeof setInterval> | null = null

// Format uptime from seconds
const formattedUptime = computed(() => {
  const seconds = localUptimeSeconds.value
  if (seconds === 0) return '...'

  const days = Math.floor(seconds / 86400)
  const hours = Math.floor((seconds % 86400) / 3600)
  const mins = Math.floor((seconds % 3600) / 60)
  const secs = seconds % 60

  const parts: string[] = []
  if (days > 0) parts.push(fluent.$t('admin-system-info-uptime-days', { count: days }))
  if (hours > 0) parts.push(fluent.$t('admin-system-info-uptime-hours', { count: hours }))
  if (mins > 0) parts.push(fluent.$t('admin-system-info-uptime-minutes', { count: mins }))
  parts.push(fluent.$t('admin-system-info-uptime-seconds', { count: secs }))

  return parts.join(' ')
})

const loadSystemInfo = async () => {
  try {
    const response = await apiClient.get('/admin/system/info')
    systemInfo.value = response.data
    localUptimeSeconds.value = response.data.uptime_seconds
    isLoading.value = false
  } catch (error) {
    console.error('Failed to load system info:', error)
    isLoading.value = false
  }
}

const checkForUpdates = async () => {
  try {
    const response = await apiClient.get('/admin/system/updates')
    updateInfo.value = response.data
  } catch (error) {
    console.error('Failed to check for updates:', error)
  }
}

// Start the uptime counter
const startUptimeCounter = () => {
  uptimeInterval = setInterval(() => {
    localUptimeSeconds.value++
  }, 1000)
}

onMounted(async () => {
  await loadSystemInfo()
  startUptimeCounter()
  // Check for updates asynchronously
  checkForUpdates()
})

onUnmounted(() => {
  if (uptimeInterval) {
    clearInterval(uptimeInterval)
    uptimeInterval = null
  }
})
</script>

<template>
  <div class="bg-surface border border-default rounded-xl p-6 flex flex-col gap-4" data-setting-anchor="system-info">
    <div class="flex items-center justify-between">
      <h2 class="text-lg font-semibold text-primary">{{ $t('admin-system-info-title') }}</h2>
      <a
        v-if="updateInfo?.update_available && updateInfo?.release_url"
        :href="updateInfo.release_url"
        target="_blank"
        class="px-3 py-1.5 bg-surface hover:bg-surface-hover border border-status-success/50 text-primary rounded-lg text-sm font-medium transition-colors flex items-center gap-2"
      >
        <span class="text-status-success inline-flex">
          <Icon name="download" />
        </span>
        {{ $t('admin-system-info-update-to', { version: updateInfo.latest_version }) }}
      </a>
    </div>

    <!-- Loading skeleton -->
    <div v-if="isLoading" class="grid grid-cols-1 sm:grid-cols-3 gap-4">
      <div v-for="i in 3" :key="i" class="bg-surface-alt rounded-lg p-4">
        <div class="h-3 w-16 bg-surface-hover rounded animate-pulse mb-2"></div>
        <div class="h-5 w-24 bg-surface-hover rounded animate-pulse"></div>
      </div>
    </div>

    <!-- System info cards -->
    <div v-else class="grid grid-cols-1 sm:grid-cols-3 gap-4">
      <div class="bg-surface-alt rounded-lg p-4">
        <h3 class="text-xs font-medium text-tertiary uppercase tracking-wide mb-1">{{ $t('admin-system-info-version') }}</h3>
        <p class="text-primary font-medium">{{ systemInfo.version }}</p>
      </div>
      <div class="bg-surface-alt rounded-lg p-4">
        <h3 class="text-xs font-medium text-tertiary uppercase tracking-wide mb-1">{{ $t('admin-system-info-environment') }}</h3>
        <p class="text-primary font-medium">{{ systemInfo.environment }}</p>
      </div>
      <div class="bg-surface-alt rounded-lg p-4">
        <h3 class="text-xs font-medium text-tertiary uppercase tracking-wide mb-1">{{ $t('admin-system-info-uptime') }}</h3>
        <p class="text-primary font-medium font-mono tabular-nums">{{ formattedUptime }}</p>
      </div>
    </div>
  </div>
</template>
