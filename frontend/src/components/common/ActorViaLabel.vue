<script setup lang="ts">
/**
 * "via MCP" beside a person's name, on anything an AI agent did with their
 * access. The one place it is worded, so a note and its line in the activity
 * read the same. Renders nothing for what the person did themselves.
 */
import type { ActorVia } from '@nosdesk/core/types/actor'

defineProps<{ via: ActorVia | null | undefined }>()
</script>

<template>
  <span
    v-if="via === 'mcp'"
    class="text-tertiary whitespace-nowrap"
    :title="$t('actor-via-mcp-title')"
  >{{ $t('actor-via-mcp') }}</span>
</template>
