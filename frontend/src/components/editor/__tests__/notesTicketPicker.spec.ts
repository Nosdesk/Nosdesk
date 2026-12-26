import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { defineComponent, h, nextTick, onMounted, ref } from 'vue'
import { EditorState, TextSelection, type Plugin } from 'prosemirror-state'
import { EditorView } from 'prosemirror-view'
import { keymap } from 'prosemirror-keymap'
import { baseKeymap } from 'prosemirror-commands'
import { sinkListItem, splitListItem } from 'prosemirror-schema-list'
import { ySyncPluginKey } from 'y-prosemirror'
import type { Node as ProseMirrorNode } from 'prosemirror-model'

// The share URL helper imports the router, and with it every view.
vi.mock('@/utils/shareUrl', () => ({
  shareableTicketUrl: (t: { number?: number; id: number }) => `/tickets/${t.number ?? t.id}`,
}))
// No people search: these tests are about `#`.
vi.mock('@/composables/useUserMentionSearch', async () => {
  const { ref } = await import('vue')
  return { useUserMentionSearch: () => ({ users: ref([]), isLoading: ref(false) }) }
})

import * as pool from '@nosdesk/core/sync/pool'
import { mountWithProviders } from '@/test/mountWithProviders'
import { schema } from '@/components/editor/schema'
import { provideCurrentTicketId } from '@/composables/currentTicket'
import MentionPicker from '@/components/editor/MentionPicker.vue'
import { collabMentionOptions, collabMentionTriggers } from '@/components/editor/collabMentions'
import {
  createMentionPlugins,
  mentionPluginKey,
  type MentionPluginOptions,
} from '@/plugins/prosemirror-mentions'

const TICKET = {
  id: 42,
  number: 12,
  title: 'Printer jams on tray 2',
  workflow_state_id: null,
  last_activity_at: '2026-11-30T00:00:00Z',
}

beforeEach(() => {
  pool.upsert('ticket', TICKET.id, { ...TICKET })
})
afterEach(() => {
  pool.remove('ticket', TICKET.id)
  document.body.innerHTML = ''
})

const paragraphDoc = () => schema.node('doc', null, [schema.node('paragraph')])
const listDoc = () =>
  schema.node('doc', null, [
    schema.node('bullet_list', null, [schema.node('list_item', null, [schema.node('paragraph')])]),
  ])

function editorAt(plugins: Plugin[], doc: ProseMirrorNode = paragraphDoc()): EditorView {
  const state = EditorState.create({ doc, plugins })
  const view = new EditorView(document.createElement('div'), { state })
  view.dispatch(view.state.tr.setSelection(TextSelection.atEnd(view.state.doc)))
  return view
}

const type = (view: EditorView, text: string) => view.dispatch(view.state.tr.insertText(text))
const pickerOf = (view: EditorView) => mentionPluginKey.getState(view.state)!

describe('notes mention options', () => {
  const handlers: Pick<MentionPluginOptions, 'onStateChange' | 'onKeyDown'> = {}

  it('suggests tickets on # in ticket notes only', () => {
    expect(collabMentionTriggers('ticket')).toEqual(['@', '#'])
    expect(collabMentionTriggers('doc')).toEqual(['@'])

    const notes = editorAt(createMentionPlugins(collabMentionOptions('ticket', handlers)))
    type(notes, '#12')
    expect(pickerOf(notes)).toMatchObject({ active: true, trigger: '#', query: '12' })

    const docsPage = editorAt(createMentionPlugins(collabMentionOptions('doc', handlers)))
    type(docsPage, '#12')
    expect(pickerOf(docsPage).active).toBe(false)
  })

  it("doesn't open on a collaborator's typing", () => {
    const view = editorAt(createMentionPlugins(collabMentionOptions('ticket', handlers)))
    view.dispatch(view.state.tr.insertText('#12').setMeta(ySyncPluginKey, { isChangeOrigin: true }))
    expect(view.state.doc.textContent).toBe('#12')
    expect(pickerOf(view).active).toBe(false)
  })

  it("keeps an open picker in step with a collaborator's edit", () => {
    const view = editorAt(createMentionPlugins(collabMentionOptions('ticket', handlers)))
    type(view, '#12')
    view.dispatch(view.state.tr.insertText('Re: ', 1).setMeta(ySyncPluginKey, { isChangeOrigin: true }))
    expect(pickerOf(view)).toMatchObject({ active: true, query: '12', from: 5 })
  })

  it("doesn't open in a code block", () => {
    const doc = schema.node('doc', null, [schema.node('code_block')])
    const view = editorAt(createMentionPlugins(collabMentionOptions('ticket', handlers)), doc)
    type(view, '#include')
    expect(pickerOf(view).active).toBe(false)
  })

  it("doesn't convert #123 on its own", () => {
    const view = editorAt(createMentionPlugins(collabMentionOptions('ticket', handlers)))
    type(view, '#12 ')
    expect(view.state.doc.textContent).toBe('#12 ')
    expect(pickerOf(view).active).toBe(false)
  })
})

/**
 * An editor with the shared picker wired the way CollaborativeEditor wires
 * it: the notes options, the mention plugins ahead of the list keymap.
 */
function mountNotes(doc: ProseMirrorNode = paragraphDoc(), currentTicket: number | null = null) {
  let view: EditorView | null = null
  const Host = defineComponent({
    setup() {
      provideCurrentTicketId(currentTicket)
      const el = ref<HTMLElement | null>(null)
      const picker = ref<InstanceType<typeof MentionPicker> | null>(null)
      onMounted(() => {
        view = new EditorView(el.value!, {
          state: EditorState.create({
            doc,
            plugins: [
              ...createMentionPlugins(
                collabMentionOptions('ticket', {
                  onStateChange: (s) => picker.value?.onStateChange(s),
                  onKeyDown: (k) => picker.value?.onKeyDown(k) ?? false,
                }),
              ),
              keymap({
                Enter: splitListItem(schema.nodes.list_item),
                Tab: sinkListItem(schema.nodes.list_item),
              }),
              keymap(baseKeymap),
            ],
          }),
        })
        view.dispatch(view.state.tr.setSelection(TextSelection.atEnd(view.state.doc)))
      })
      return () => h('div', [h('div', { ref: el }), h(MentionPicker, { ref: picker, view: () => view })])
    },
  })
  const wrapper = mountWithProviders(Host)
  return { wrapper, view: () => view! }
}

const press = (view: EditorView, key: string) =>
  view.dom.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }))
/** The popover unmounts a tick or two after it closes. */
const expectClosed = () => vi.waitFor(() => expect(dropdown()).toBeNull())
const dropdown = () => document.body.querySelector('.mention-dropdown')

function ticketLinks(doc: ProseMirrorNode) {
  const links: Record<string, unknown>[] = []
  doc.descendants((node) => {
    if (node.type.name === 'ticket_link') links.push(node.attrs)
  })
  return links
}

describe('the ticket picker in notes', () => {
  it('shows matching tickets as a suggestion', async () => {
    const { view, wrapper } = mountNotes()
    type(view(), '#12')
    await nextTick()
    expect(dropdown()?.textContent).toContain('Printer jams on tray 2')
    expect(view().state.doc.textContent).toBe('#12')
    wrapper.unmount()
  })

  it.each(['Enter', 'Tab'])('%s links the suggested ticket in place of #query', async (key) => {
    const { view, wrapper } = mountNotes()
    type(view(), '#12')
    await nextTick()
    press(view(), key)
    await nextTick()

    expect(ticketLinks(view().state.doc)).toEqual([{ ychange: null, ticketId: '42', href: '/tickets/12' }])
    expect(view().state.doc.textContent).toBe(' ')
    await expectClosed()
    wrapper.unmount()
  })

  it('a click links the ticket', async () => {
    const { view, wrapper } = mountNotes()
    type(view(), '#print')
    await nextTick()
    const row = dropdown()!.querySelector('button')!
    // Held, so the press doesn't blur the editor and close the picker first.
    const down = new MouseEvent('mousedown', { bubbles: true, cancelable: true })
    row.dispatchEvent(down)
    expect(down.defaultPrevented).toBe(true)
    row.click()
    await nextTick()

    expect(ticketLinks(view().state.doc)).toEqual([{ ychange: null, ticketId: '42', href: '/tickets/12' }])
    wrapper.unmount()
  })

  it.each(['Enter', 'Tab'])('%s picks inside a list item instead of splitting or indenting it', async (key) => {
    const { view, wrapper } = mountNotes(listDoc())
    type(view(), '#12')
    await nextTick()
    press(view(), key)

    expect(ticketLinks(view().state.doc)).toHaveLength(1)
    const list = view().state.doc.child(0)
    expect(list.childCount).toBe(1)
    expect(list.child(0).childCount).toBe(1)
    wrapper.unmount()
  })

  it('Escape leaves the text as typed', async () => {
    const { view, wrapper } = mountNotes()
    type(view(), '#12')
    await nextTick()
    press(view(), 'Escape')
    await nextTick()

    expect(view().state.doc.textContent).toBe('#12')
    expect(ticketLinks(view().state.doc)).toEqual([])
    await expectClosed()
    wrapper.unmount()
  })

  it('clicking away leaves the text as typed', async () => {
    const { view, wrapper } = mountNotes()
    type(view(), '#12')
    await nextTick()
    view().dom.dispatchEvent(new FocusEvent('blur'))
    await nextTick()

    expect(view().state.doc.textContent).toBe('#12')
    await expectClosed()
    wrapper.unmount()
  })

  it("Enter with no match isn't taken by the picker", async () => {
    const { view, wrapper } = mountNotes()
    type(view(), '#999')
    await nextTick()
    expect(dropdown()?.textContent).toContain('editor-ticket-picker-empty')
    press(view(), 'Enter')

    expect(ticketLinks(view().state.doc)).toEqual([])
    expect(view().state.doc.childCount).toBe(2)
    wrapper.unmount()
  })

  it.each(['#12', '#1', '#print'])("doesn't offer the ticket being written on for %s", async (query) => {
    const { view, wrapper } = mountNotes(paragraphDoc(), TICKET.id)
    type(view(), query)
    await nextTick()
    expect(dropdown()?.textContent).not.toContain('Printer jams on tray 2')
    press(view(), 'Tab')
    expect(ticketLinks(view().state.doc)).toEqual([])
    wrapper.unmount()
  })

  it('leaves focus in the editor while it is open', async () => {
    const { view, wrapper } = mountNotes()
    view().focus()
    type(view(), '#12')
    await vi.waitFor(() => expect(dropdown()).not.toBeNull())
    await nextTick()
    expect(dropdown()!.contains(document.activeElement)).toBe(false)
    wrapper.unmount()
  })
})
