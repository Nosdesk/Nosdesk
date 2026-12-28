// Flat ESLint config for the Vue 3 + TypeScript frontend.
//
// Stack:
//   - eslint-plugin-vue (flat/essential)  parser + Vue 3 bug-catching rules.
//   - @vue/eslint-config-typescript       wires vue-eslint-parser to use
//                                         @typescript-eslint/parser inside
//                                         <script lang="ts">. Recommended
//                                         TS rules without type-check (the
//                                         type-aware preset doubles lint
//                                         time and is redundant alongside
//                                         our existing vue-tsc step).
//
// Why "essential" not "strongly-recommended" or "recommended":
//   The codebase predates ESLint, so layering style rules on top would
//   produce thousands of warnings on day one. essential limits us to
//   correctness rules, which we can act on. Style/strict tiers can be
//   added in a follow-up PR.
//
// Companion check: scripts/check-view-roots.mjs enforces the contextual
// "route views must be single-root" rule that's specific to App.vue's
// <Transition mode="out-in">. eslint-plugin-vue dropped multi-root
// detection for Vue 3 (fragments are legal at the language level), so
// that script remains the only enforcement of this constraint and is
// invoked alongside ESLint via `npm run lint`.

import pluginVue from 'eslint-plugin-vue'
import unusedImports from 'eslint-plugin-unused-imports'
import { defineConfigWithVueTs, vueTsConfigs } from '@vue/eslint-config-typescript'
import workspaceQueryKey from './scripts/eslint-rules/workspace-query-key.mjs'
import fileDownload from './scripts/eslint-rules/file-download.mjs'

// The local rules, as one plugin: flat config refuses two different objects
// under the same plugin name for a file.
const nosdesk = {
  rules: { 'workspace-query-key': workspaceQueryKey, 'file-download': fileDownload },
}

export default defineConfigWithVueTs(
  {
    // Anything ESLint would otherwise crawl that we don't author.
    ignores: [
      'dist/**',
      'node_modules/**',
      'public/**',
      'scripts/**',
    ],
  },

  pluginVue.configs['flat/essential'],
  vueTsConfigs.recommended,

  {
    plugins: {
      // Auto-fixable companion to no-unused-vars: removes unused
      // import declarations (the TS rule reports them but won't
      // strip them). Kept on so future unused imports get cleaned
      // up by `npm run lint:fix`.
      'unused-imports': unusedImports,
    },
    rules: {
      // View files use PascalCase filenames as their de-facto component
      // name. defineOptions({ name }) is added on a per-file basis when
      // the framework needs the name (KeepAlive matching, devtools).
      'vue/multi-word-component-names': 'off',

      // A <button> without `type` is `submit`, so inside a form it submits
      // the form on click. Every button says what it is; the default is
      // `type="button"` and only a form's real submit says `submit`.
      'vue/html-button-has-type': 'error',

      // A component used in a template must be imported. An unresolved one
      // renders as an unknown element with no warning in a production build
      // (the PDF viewer lost its back button that way). The router's and
      // fluent-vue's components are registered globally.
      'vue/no-undef-components': ['error', { ignorePatterns: ['^Router(Link|View)$', '^i18n$'] }],

      // Auto-strip unused imports. Pairs with no-unused-vars below
      // (which keeps reporting unused locals/args/caught errors).
      'unused-imports/no-unused-imports': 'error',

      // The codebase is heavy on intentional `any` at integration
      // boundaries (axios error shapes, pre-typed third-party code).
      // Promote to 'warn' later once those sites are typed.
      '@typescript-eslint/no-explicit-any': 'off',

      // Frequent in event handlers like `(e) => void store.action()` and
      // in defineEmits typings. Strict mode would flag valid patterns.
      '@typescript-eslint/no-unused-expressions': 'off',

      // False-positive on TypeScript union types in template attribute
      // bindings, e.g. `:status="value as 'open' | 'closed'"` reads
      // the type-cast `|` as a Vue 1.x filter pipe. The codebase
      // doesn't use Vue 1 filters anywhere (Vue 3 removed them), so
      // disabling the rule loses no real coverage.
      'vue/no-deprecated-filter': 'off',

      // Allow `_prefix` to mark intentionally unused params/destructures,
      // matching the convention already in use across the codebase.
      '@typescript-eslint/no-unused-vars': [
        'error',
        {
          argsIgnorePattern: '^_',
          varsIgnorePattern: '^_',
          caughtErrorsIgnorePattern: '^_',
          destructuredArrayIgnorePattern: '^_',
        },
      ],
    },
  },

  // File and media URLs go through the platform's asset resolver. On web it
  // returns the path as is; in the mobile app a relative `/api/files/...`
  // would resolve against `tauri://localhost` and carry no bearer, so the
  // resolver rewrites it to the scheme the app proxies (see
  // `@nosdesk/core/transport` `assetUrl`). An image binds its src through
  // `<AssetImg>`; a script-built element uses `assetUrl`.
  {
    files: ['src/**/*.vue', 'src/**/*.ts'],
    ignores: [
      // The component itself.
      'src/components/common/AssetImg.vue',
      '**/__tests__/**',
      '**/*.spec.ts',
    ],
    rules: {
      'vue/no-restricted-v-bind': [
        'error',
        ...['img', 'video', 'audio', 'source'].map((element) => ({
          argument: 'src',
          element,
          message: `Bind an image through <AssetImg>, or resolve the URL with assetUrl, so it loads in the mobile app.`,
        })),
      ],
      'no-restricted-syntax': [
        'error',
        {
          selector: "AssignmentExpression[left.type='MemberExpression'][left.property.name='src']",
          message: 'Resolve the URL with assetUrl (or use <AssetImg>) so it loads in the mobile app, then disable this line with the reason.',
        },
      ],
    },
  },

  // Query keys carry the workspace (src/queries/workspaceQuery.ts). A local
  // rule rather than a no-restricted-syntax selector: that rule takes one
  // severity for all its selectors and a later block replaces the one above,
  // and the assetUrl check stays an error while this one warns until every
  // key has moved. The requester portal keeps its own keys.
  {
    files: ['src/**/*.vue', 'src/**/*.ts'],
    ignores: [
      'src/portal/**',
      'src/queries/workspaceQuery.ts',
      // The teardown, which walks every entry and the account's keys.
      'src/stores/workspaceReset.ts',
      '**/__tests__/**',
      '**/*.spec.ts',
    ],
    plugins: { nosdesk },
    rules: {
      'nosdesk/workspace-query-key': 'warn',
    },
  },

  // Files are saved through the platform (src/platform/files.ts): the mobile
  // app's webview ignores `<a download>`, so a raw download link saves nothing
  // there. A local rule for the same reason as the one above: the template
  // and script checks share one severity and don't replace the assetUrl
  // block's `vue/no-restricted-v-bind` and `no-restricted-syntax`.
  {
    files: ['src/**/*.vue', 'src/**/*.ts'],
    ignores: [
      'src/components/common/DownloadLink.vue',
      'src/platform/files.ts',
      '**/__tests__/**',
      '**/*.spec.ts',
    ],
    plugins: { nosdesk },
    rules: {
      'nosdesk/file-download': 'error',
    },
  },
)
