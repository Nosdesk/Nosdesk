<!--
The setup flow (docs/plans/onboarding-1.2/10-setup-flow.md): a new staff
member's essentials, one screen each, the way a new iPhone sets up. Every
step has "Set up later in Settings", and "Skip setup" leaves the whole flow.
It runs once per part, before the workspace and never over it: a person's
own steps once per account, the workspace's steps once per workspace for the
first admin to get there (`setupFlowSteps.ts`). Finish setting up in Settings
opens any single step again (`/welcome/<step>?return=<path>`).
-->
<script setup lang="ts">
import { computed, nextTick, onMounted, ref, shallowRef, watch, type Component } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useFluent } from 'fluent-vue'
import { useAuthStore } from '@/stores/auth'
import { setupService, type SetupState } from '@nosdesk/core/services/setupService'
import { isTauriRuntime } from '@/platform/runtime'
import { activeWorkspaceSlug } from '@/services/activeWorkspace'
import Button from '@/components/common/Button.vue'
import Icon from '@/components/common/Icon.vue'
import LogoIcon from '@/components/icons/LogoIcon.vue'
import Spinner from '@/components/common/Spinner.vue'
import {
  stepsFor,
  stepById,
  personalSteps,
  workspaceSteps,
  bodyKeyOf,
  titleKeyOf,
  type SetupFlowFacts,
  type SetupFlowStep,
  type SetupFlowStepId,
} from '@/components/setupFlow/setupFlowSteps'
import { recordSetupFlowDone, recordWorkspaceSetUp } from '@/components/setupFlow/setupFlowState'
import StepLanguage from '@/components/setupFlow/steps/StepLanguage.vue'
import StepLook from '@/components/setupFlow/steps/StepLook.vue'
import StepNotifications from '@/components/setupFlow/steps/StepNotifications.vue'
import StepPhone from '@/components/setupFlow/steps/StepPhone.vue'
import StepRequests from '@/components/setupFlow/steps/StepRequests.vue'
import StepTeam from '@/components/setupFlow/steps/StepTeam.vue'
import StepBringData from '@/components/setupFlow/steps/StepBringData.vue'
import StepAreas from '@/components/setupFlow/steps/StepAreas.vue'

const COMPONENTS: Record<SetupFlowStepId, Component> = {
  language: StepLanguage,
  look: StepLook,
  notifications: StepNotifications,
  phone: StepPhone,
  requests: StepRequests,
  team: StepTeam,
  'bring-data': StepBringData,
  areas: StepAreas,
}

const route = useRoute()
const router = useRouter()
const fluent = useFluent()
const authStore = useAuthStore()

const setup = ref<SetupState | null>(null)
const loaded = ref(false)
const permission = ref<NotificationPermission | 'unsupported'>(
  'Notification' in window ? Notification.permission : 'unsupported',
)

const facts = computed<SetupFlowFacts>(() => ({
  isAdmin: authStore.isAdmin,
  personalPending: authStore.user?.setup_flow_pending === true,
  inApp: isTauriRuntime(),
  notificationPermission: permission.value,
  setup: setup.value,
}))

/** Opened from Finish setting up: one step, then back to where they were. */
const returnTo = computed(() => {
  const r = route.query.return
  return typeof r === 'string' && r.startsWith('/') && !r.startsWith('//') ? r : null
})
const single = computed(() => returnTo.value !== null)

const steps = computed<SetupFlowStep[]>(() => {
  if (single.value) {
    const s = stepById(String(route.params.step ?? ''))
    return s ? [s] : []
  }
  return stepsFor(facts.value)
})

const index = computed(() => {
  const id = route.params.step
  const i = steps.value.findIndex((s) => s.id === id)
  return i === -1 ? 0 : i
})
const step = computed(() => steps.value[index.value])
const isLast = computed(() => index.value === steps.value.length - 1)
const stepRef = shallowRef<{ commit?: () => Promise<void> } | null>(null)
const saving = ref(false)
const error = ref('')
const heading = ref<HTMLElement | null>(null)

onMounted(async () => {
  if (authStore.isAdmin) {
    try {
      setup.value = await setupService.get()
    } catch {
      setup.value = null
    }
  }
  loaded.value = true
})

// Each step is a new page in all but the URL: move focus to its title.
watch(
  () => step.value?.id,
  async () => {
    error.value = ''
    await nextTick()
    heading.value?.focus()
  },
)

/** Finishing or leaving the walk ("Skip setup" included) counts for each part
 *  it held: the person's own, on their account, and the workspace's, on the
 *  workspace, so the next admin isn't walked through it again. */
function leave(to?: string) {
  if (!single.value) {
    const walked = steps.value
    if (authStore.user && walked.some((s) => personalSteps(facts.value).includes(s))) {
      void recordSetupFlowDone(authStore.user)
    }
    if (walked.some((s) => workspaceSteps(facts.value).includes(s))) {
      void recordWorkspaceSetUp(activeWorkspaceSlug())
    }
  }
  void router.replace(to ?? returnTo.value ?? { name: 'home', params: route.params.workspace ? { workspace: route.params.workspace } : {} })
}

function goTo(i: number) {
  const next = steps.value[i]
  if (!next) return leave()
  void router.push({ name: 'setup-flow', params: { ...route.params, step: next.id }, query: route.query })
}

async function next() {
  error.value = ''
  saving.value = true
  try {
    await stepRef.value?.commit?.()
  } catch {
    error.value = fluent.$t('setup-flow-save-failed')
    return
  } finally {
    saving.value = false
  }
  if (single.value || isLast.value) return leave()
  goTo(index.value + 1)
}

function later() {
  if (single.value) return leave()
  goTo(index.value + 1)
}

function back() {
  if (index.value > 0) router.back()
}

/** Each step gets only what it takes, so nothing falls through to its root. */
const stepProps = computed(() => {
  switch (step.value?.id) {
    case 'requests':
      return { setup: setup.value }
    case 'notifications':
      return { onChanged: refreshPermission }
    case 'bring-data':
      return { onLeave: leave }
    default:
      return {}
  }
})

function refreshPermission() {
  permission.value = 'Notification' in window ? Notification.permission : 'unsupported'
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col bg-surface">
    <header class="flex items-center justify-between px-4 py-3 sm:px-6">
      <button
        v-if="index > 0 && !single"
        type="button"
        class="inline-flex items-center gap-1 rounded-md px-2 py-1.5 text-sm text-secondary hover:text-primary focus-visible:outline-2 focus-visible:outline-accent"
        @click="back"
      >
        <Icon name="chevronLeft" size="sm" aria-hidden="true" />
        {{ $t('setup-flow-back') }}
      </button>
      <LogoIcon v-else class="h-7 w-7" aria-hidden="true" />
      <button
        v-if="!single"
        type="button"
        class="rounded-md px-2 py-1.5 text-sm text-secondary hover:text-primary focus-visible:outline-2 focus-visible:outline-accent"
        @click="leave()"
      >
        {{ $t('setup-flow-skip') }}
      </button>
    </header>

    <main class="flex min-h-0 flex-1 flex-col overflow-y-auto">
      <div v-if="!loaded || !step" class="flex flex-1 items-center justify-center">
        <Spinner class="text-accent" />
      </div>
      <div v-else :key="step.id" class="mx-auto flex w-full max-w-md flex-1 flex-col gap-8 px-5 pb-6 pt-6 sm:pt-12">
        <div class="flex flex-col items-center gap-4 text-center">
          <span aria-hidden="true" class="flex h-14 w-14 items-center justify-center rounded-2xl bg-accent/10 text-accent-on-tint">
            <Icon :name="step.icon" size="xl" />
          </span>
          <h1 ref="heading" tabindex="-1" class="text-2xl font-semibold tracking-tight text-primary outline-none sm:text-3xl">
            {{ $t(titleKeyOf(step, facts)) }}
          </h1>
          <p class="text-base text-secondary">{{ $t(bodyKeyOf(step, facts)) }}</p>
        </div>

        <component
          :is="COMPONENTS[step.id]"
          ref="stepRef"
          v-bind="stepProps"
        />

        <p v-if="error" role="alert" class="text-sm text-status-error">{{ error }}</p>

        <div class="mt-auto flex flex-col items-stretch gap-2 pt-4">
          <Button type="button" size="lg" :loading="saving" @click="next">
            {{ isLast && !single ? $t('setup-flow-start') : single ? $t('setup-flow-done') : $t('setup-flow-continue') }}
          </Button>
          <Button v-if="single || !isLast" type="button" variant="ghost" @click="later">
            {{ step.id === 'bring-data' ? $t('setup-flow-bring-data-fresh') : $t('setup-flow-later') }}
          </Button>
        </div>
      </div>
    </main>
  </div>
</template>
