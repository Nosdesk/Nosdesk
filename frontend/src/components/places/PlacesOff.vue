<!--
Places with the area turned off for the workspace. A deep link lands here,
never on a 404: the places are kept, and this says why they aren't shown
and gives the way back.
-->
<script setup lang="ts">
import LinkButton from '@/components/common/LinkButton.vue'
</script>

<template>
  <div class="flex h-full items-start justify-center p-6 sm:p-10" data-testid="places-off">
    <div class="flex max-w-md flex-col items-start gap-3">
      <h1 class="text-lg font-semibold text-primary">{{ $t('places-off-title') }}</h1>
      <p class="text-sm text-secondary">{{ $t('places-off-body') }}</p>
      <LinkButton to="/" variant="secondary" size="sm">{{ $t('places-off-back') }}</LinkButton>
    </div>
  </div>
</template>
