<!--
A person's work on their page (location 1.2): the client they belong to,
and the site they work at. One card, since the client decides which sites
fit: changing it clears a work site of another client, and the row under
it shows that at once.

Each row shows only once the workspace has something to choose, so a
workspace with sites and no clients reads one row, and the page shows no
card with neither.
-->
<script setup lang="ts">
import SectionCard from '@/components/common/SectionCard.vue'
import UserClientField from './UserClientField.vue'
import UserWorkSiteField from './UserWorkSiteField.vue'

withDefaults(
  defineProps<{
    uuid: string
    /** The workspace has a client. */
    showClient: boolean
    /** The workspace has a site, or this person works at one. */
    showWorkSite: boolean
    /** The viewer may change where they work. */
    workSiteEditable: boolean
    /** The person's name, for the phone's back control. */
    name?: string
  }>(),
  { name: '' },
)
</script>

<template>
  <SectionCard content-padding="p-4" data-testid="user-work">
    <template #title>{{ $t('user-work-title') }}</template>
    <div class="flex flex-col gap-4">
      <UserClientField v-if="showClient" :uuid="uuid" />
      <UserWorkSiteField v-if="showWorkSite" :uuid="uuid" :editable="workSiteEditable" :name="name" />
    </div>
  </SectionCard>
</template>
