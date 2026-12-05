<!--
Development only: an action said in words, beside a page's one filled
button. Accent is what can be pressed; on touch it keeps a 44 px target.
-->
<template>
  <button type="button" class="inline-flex shrink-0 items-center rounded font-medium text-accent hover:underline pointer-coarse:min-h-11">
    <slot />
  </button>
</template>
