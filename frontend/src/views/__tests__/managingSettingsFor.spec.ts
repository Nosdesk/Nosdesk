import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { defineComponent, h, resolveComponent } from 'vue'
import { mount } from '@vue/test-utils'
import { FluentBundle, FluentResource } from '@fluent/bundle'
import { createFluentVue } from 'fluent-vue'
import { describe, expect, it } from 'vitest'
import { droppedEdgeSpaces } from '../../../scripts/check-edge-spaces.mjs'

describe('"Managing settings for" and the name', () => {
  it.each(['en-US', 'fr-FR', 'nl-NL'])('is one message with the name in it in %s', (locale) => {
    const bundle = new FluentBundle(locale, { useIsolating: false })
    const file = join(__dirname, '../../../../i18n/locales', locale, 'main.ftl')
    bundle.addResource(new FluentResource(readFileSync(file, 'utf8')))
    const Line = defineComponent({
      render: () =>
        h(resolveComponent('i18n'), { path: 'user-settings-managing', tag: 'p' }, {
          name: () => h('b', 'Ella Martin'),
          email: () => h('i', 'ella@example.test'),
        }),
    })
    const w = mount(Line, { global: { plugins: [createFluentVue({ bundles: [bundle] })] } })
    expect(w.text()).toMatch(/^\S.* Ella Martin \(ella@example\.test\)$/)
    expect(w.find('b').exists()).toBe(true)
    expect(bundle.formatPattern(bundle.getMessage('user-settings-managing-no-email')!.value!, { name: 'Ella' })).toMatch(/^\S.* Ella$/)
  })
})

describe('check-edge-spaces', () => {
  const lines = (body: string) => droppedEdgeSpaces(`<template>${body}</template>`).length

  it('finds a space Vue drops', () => {
    expect(lines('<p><span>{{ a }} </span><b>{{ b }}</b></p>')).toBe(1)
    expect(lines('<p>{{ a }}<span v-if="b"> {{ b }}</span></p>')).toBe(1)
  })
  it('leaves alone spaces Vue keeps, and layout', () => {
    expect(lines('<p>{{ a }} <span>{{ b }}</span></p>')).toBe(0)
    expect(lines('<p><span> ({{ a }})</span></p>')).toBe(0)
    expect(lines('<p>\n  {{ a }}\n</p>')).toBe(0)
  })
})
