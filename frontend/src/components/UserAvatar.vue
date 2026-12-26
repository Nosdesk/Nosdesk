<script setup lang="ts">
import { unseenPersonLabel } from '@nosdesk/core/utils/personName'
import { isUnresolvedUser } from '@/sync/unresolvedUsers'
import { computed, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { usePerson } from '@nosdesk/core/sync/people'
import { assetUrl } from '@nosdesk/core/transport'
import { isErased } from '@nosdesk/core/utils/personName'
import Icon from '@/components/common/Icon.vue'

interface Props {
  /** UUID of the user to render. When set, the user's name and
   *  avatar are sourced live from the sync pool: lazy-fetched on
   *  miss and updated automatically when a `user.updated` SSE
   *  frame arrives. This is the supported path for any consumer
   *  that has a uuid in hand. */
  uuid?: string | null
  /** Display-name fallback. Used when no uuid is supplied (guest
   *  senders, presence rows without a backing user, chrome that
   *  doesn't want a pool round-trip) or while the pool row is
   *  still resolving. */
  fallbackName?: string
  /** Avatar URL fallback. Same semantics as fallbackName. */
  fallbackAvatar?: string | null
  /** Show name text next to avatar */
  showName?: boolean
  /** Avatar size */
  size?: 'xxs' | 'xs' | 'sm' | 'md' | 'lg' | 'xl' | 'full'
  /** Text classes for the name, in place of the size's own: for a row
   *  whose other text the name should match. */
  nameClass?: string
  /** Whether clicking navigates to the user profile. Only
   *  meaningful when uuid is set. */
  clickable?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  showName: true,
  size: 'md',
  clickable: true,
})

const router = useRouter()

// Live row from the sync pool. Null while the row hasn't loaded
// or when uuid is unset; usePerson batches and dispatches the
// lazy fetch when a referenced uuid isn't already in the pool.
const liveUser = usePerson(() => props.uuid)

// An erased person's name is already "Erased person". A key the server won't resolve
// for this viewer (someone a requester may not know of, a former colleague
// named only by key) reads "Someone", never a blank name and "?".
const displayName = computed<string>(() => {
  const name = liveUser.value?.name || props.fallbackName || ''
  if (name) return name
  return isUnresolvedUser(props.uuid) ? unseenPersonLabel() : ''
})

// "Erased person" is a label, not a name, so it has no initials: the circle
// shows a plain person instead of what would read as someone called E.P.
const erased = computed(() => isErased(liveUser.value))

// Pick between the 48x48 `avatar_thumb` and the 200x200
// `avatar_url`. Small chips upscale the thumb cleanly; the
// xl badge in the user menu and the `full` profile shot need
// the full-res original or they noticeably blur. The fallback
// from the caller wins only if neither pool field is set.
const prefersFullRes = computed<boolean>(
  () => props.size === 'xl' || props.size === 'full',
)

const avatarUrl = computed<string | null>(() => {
  const thumb = liveUser.value?.avatar_thumb ?? null
  const full = liveUser.value?.avatar_url ?? null
  const primary = prefersFullRes.value ? full : thumb
  const secondary = prefersFullRes.value ? thumb : full
  const resolved = primary ?? secondary ?? props.fallbackAvatar ?? null
  // Resolve the stored `/uploads/...` path for the current runtime: identity on
  // web (same origin as the API), the `nosdesk-asset://` proxy scheme on mobile
  // (the webview's `tauri://localhost` origin can't load a bare API path).
  return resolved ? assetUrl(resolved) : null
})

/**
 * "Loading" state: caller passed a UUID (so they're identifying
 * a user by id) but neither a resolved name nor an avatar URL
 * has arrived yet. Without this gate we'd render the initials
 * fallback with `getBackgroundColor(uuid)`, which produces a
 * UUID-derived hue (typically purple, since hex-prefixed UUIDs
 * land in the same bucket of the HSL colour wheel) that then
 * jumps to a name-derived hue once the user resolves. The
 * skeleton state hides that flash.
 *
 * Once the row resolves the colour stays stable: it's derived
 * from the actual display name, not the uuid.
 */
const isLoading = computed<boolean>(
  () => !!props.uuid && !displayName.value && !avatarUrl.value,
)

// Generate initials from name
const getInitials = (name: string) => {
  if (!name) return '?'

  const parts = name.split(/[\s-]+/)
  return parts
    .filter(part => part.length > 0)
    .map(word => word.charAt(0))
    .join('')
    .toUpperCase()
    .slice(0, 2) || '?'
}

// Generate consistent color from name
const getBackgroundColor = (name: string) => {
  if (!name) return 'hsl(200, 70%, 35%)'

  const firstLetter = name.charAt(0).toUpperCase()
  const position = firstLetter.charCodeAt(0) - 65
  const hue = Math.abs(position % 26) * (360 / 26)

  return `hsl(${hue}, 70%, 35%)`
}

// Size classes
// Text sizes use rem units (or Tailwind scale tokens) so they scale
// proportionally with the document root rather than being fixed pixels.
const sizeClasses = computed(() => {
  const sizes = {
    xxs: { base: 'h-4 w-4', text: 'text-5xs' },
    xs: { base: 'h-5 w-5', text: 'text-4xs' },
    sm: { base: 'h-6 w-6', text: 'text-xs' },
    md: { base: 'h-8 w-8', text: 'text-sm' },
    lg: { base: 'h-9 w-9', text: 'text-base' },
    xl: { base: 'h-14 w-14', text: 'text-2xl' },
    full: { base: 'w-full h-full', text: 'text-4xl' }
  }
  return sizes[props.size] || sizes.md
})

const erasedIconSize = computed(() => {
  const sizes = { xxs: 'xs', xs: 'xs', sm: 'sm', md: 'sm', lg: 'md', xl: 'xl', full: '2xl' } as const
  return sizes[props.size] || sizes.md
})

const nameTextClasses = computed(() => {
  if (props.nameClass) return `truncate ${props.nameClass}`
  const base = 'text-primary truncate'
  switch (props.size) {
    case 'xs': return `${base} text-3xs`
    case 'sm': return `${base} text-xs`
    case 'lg': return `${base} text-sm`
    case 'full': return `${base} text-xl`
    default: return `${base} text-sm`
  }
})

const navigateToProfile = () => {
  if (props.clickable && props.uuid) {
    router.push(`/users/${props.uuid}`)
  }
}

// Track the photo. `imageLoaded` starts its fade in over the initials, so the
// circle is never an empty gap while the bytes arrive; `photoShown` hides the
// initials once the photo is fully in, so a transparent upload doesn't show
// them through it; `imageFailed` keeps the initials for good. All three reset
// when the URL changes.
const imageLoaded = ref(false)
const photoShown = ref(false)
const imageFailed = ref(false)

watch(avatarUrl, () => {
  imageLoaded.value = false
  photoShown.value = false
  imageFailed.value = false
})

const hasPhoto = computed(() => !!avatarUrl.value && !imageFailed.value)

const onImgLoad = () => {
  imageLoaded.value = true
  // Reduced motion has no fade, so no transitionend will say it's done.
  if (window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) photoShown.value = true
}

// A cached image can already be `complete` before `@load` binds, which would
// otherwise strand it at opacity 0. It needs no fade either.
const onImgMount = (el: unknown) => {
  const img = el as HTMLImageElement | null
  if (img?.complete && img.naturalWidth > 0) {
    imageLoaded.value = true
    photoShown.value = true
  }
}
</script>

<template>
  <div
    class="flex items-center"
    :class="[
      { 'cursor-pointer hover:opacity-80': clickable && uuid },
      size === 'full' ? 'h-full aspect-square' : '',
      // `min-w-0` only when a name is rendered: it lets the name span's
      // `truncate` engage in a width-constrained parent. The avatar
      // itself is already `flex-shrink-0`, so it can't be squashed.
      showName ? 'gap-2 min-w-0' : ''
    ]"
    @click="navigateToProfile"
  >
    <!-- Avatar wrapper for theme effects. The themes style its first child div
         as the initials circle and filter any img inside it, so the photo is
         layered over the initials as a sibling rather than wrapped with them. -->
    <div
      class="avatar-themed relative rounded-full flex-shrink-0"
      :class="sizeClasses.base"
      :title="isLoading ? undefined : displayName || 'User'"
    >
      <!-- Skeleton or initials, crossfaded. mode="out-in" prevents stacked
           overlap during the swap so the circle stays a single silhouette.
           The skeleton pulses on a neutral surface tone, never a UUID-derived
           hue, so the resolve doesn't flash a different colour into place. -->
      <Transition name="avatar-resolve" mode="out-in">
        <!-- Loading: skeleton pulse while the pool row resolves. Same
             pattern the rest of the app uses (TicketRowSkeleton, etc.). -->
        <div
          v-if="isLoading"
          key="loading"
          class="w-full h-full rounded-full bg-surface-alt animate-pulse"
          aria-hidden="true"
        />
        <div
          v-else-if="erased"
          key="erased"
          class="w-full h-full rounded-full bg-surface-alt text-secondary flex items-center justify-center"
        >
          <Icon name="user" :size="erasedIconSize" />
        </div>
        <!-- Initials: the base layer under a photo, and all there is without
             one. With a photo, screen readers get its alt text instead, and
             the initials go once it has faded in. -->
        <div
          v-else
          key="initials"
          :class="[sizeClasses.text, { invisible: photoShown }]"
          class="type-fixed w-full h-full rounded-full flex items-center justify-center font-medium text-white"
          :style="{ backgroundColor: getBackgroundColor(displayName) }"
          :aria-hidden="hasPhoto ? 'true' : undefined"
        >
          {{ getInitials(displayName) }}
        </div>
      </Transition>
      <!-- The photo fades in over the initials once it decodes; a failed load
           leaves the initials. :key on the URL forces element recreation when
           it changes, bypassing the browser cache and re-running the fade.
           A plain <img> for the element ref; avatarUrl is resolved through
           assetUrl above. -->
      <!-- eslint-disable vue/no-restricted-v-bind -->
      <img
        v-if="!isLoading && hasPhoto"
        :key="`img:${avatarUrl}`"
        :ref="onImgMount"
        :src="avatarUrl ?? undefined"
        :alt="displayName || 'User'"
        class="absolute inset-0 w-full h-full rounded-full object-cover transition-opacity duration-200 motion-reduce:transition-none"
        :class="imageLoaded ? 'opacity-100' : 'opacity-0'"
        loading="lazy"
        @load="onImgLoad"
        @error="imageFailed = true"
        @transitionend="photoShown = true"
      />
      <!-- eslint-enable vue/no-restricted-v-bind -->
    </div>

    <!-- Name text. While loading, render a width-matched
         skeleton bar instead of the eventual name so the row
         doesn't shift width when the user resolves. -->
    <span v-if="showName && displayName" :class="nameTextClasses">
      {{ displayName }}
    </span>
    <span
      v-else-if="showName && isLoading"
      class="h-3 w-20 rounded bg-surface-alt animate-pulse"
      aria-hidden="true"
    />
  </div>
</template>

<style scoped>
/* Crossfade between loading skeleton, image, and initials so
   the circle morphs in place rather than snap-replacing. Short
   enough to feel responsive (the data is usually local cache);
   long enough that a quick resolve doesn't look like a glitch. */
.avatar-resolve-enter-active,
.avatar-resolve-leave-active {
  transition: opacity 160ms ease-out;
}
.avatar-resolve-enter-from,
.avatar-resolve-leave-to {
  opacity: 0;
}

@media (prefers-reduced-motion: reduce) {
  .avatar-resolve-enter-active,
  .avatar-resolve-leave-active {
    transition: opacity 80ms linear;
  }
}
</style>
