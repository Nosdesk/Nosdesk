<script setup lang="ts">
/**
 * A person's name, resolved through the users directory, as plain text
 * that wraps. Its own component for the same reason as `UserCell`: it
 * keeps its own reactive scope, so the name arrives even inside a row
 * under `v-memo`.
 */
import { computed } from 'vue'
import { unseenPersonLabel } from '@nosdesk/core/utils/personName'
import { useUsersDirectory } from '@/composables/useUsersDirectory'
import { isUnresolvedUser } from '@/sync/unresolvedUsers'

const props = defineProps<{ uuid: string }>()

const { getUserHandle } = useUsersDirectory()
// A key the server won't resolve for this viewer reads "Someone".
const name = computed(
  () =>
    getUserHandle(props.uuid).user.value?.name ||
    (isUnresolvedUser(props.uuid) ? unseenPersonLabel() : ''),
)
</script>

<template>
  <span v-if="name" class="[overflow-wrap:anywhere]">{{ name }}</span>
</template>
