// capture-ref.mjs URL OUTDIR [modes...]: reference captures of the original web client (1180x761 @2x).
import { open, dump } from './lib.mjs'
import { writeFileSync } from 'node:fs'
const [url, out, ...modes] = process.argv.slice(2)
const all = modes.length ? modes : ['empty', 'main', 'picker', 'settings', 'update', 'korean', 'english', 'code']
const sidebarFolder = (page, name) => page.locator('[class*="sidebar"], nav, aside').getByText(name, { exact: true }).first()
async function expand(page, name) {
  const folder = page.getByText(name, { exact: true }).first()
  const expanded = await folder.evaluate(el => el.closest('[aria-expanded]')?.getAttribute('aria-expanded'))
  if (expanded !== 'true') { await folder.click(); await page.waitForTimeout(400) }
}
async function openSession(page, folder, text) {
  await expand(page, folder)
  await page.getByText(text).first().click()
  await page.waitForTimeout(2500)
}
async function shot(page, name, sel = 'body') {
  await page.mouse.move(1179, 700)
  await page.waitForTimeout(400)
  await page.screenshot({ path: `${out}/${name}.png` })
  writeFileSync(`${out}/${name}.dom.txt`, await dump(page, sel, 1500))
  console.log('saved', name)
}
for (const mode of all) {
  const update = mode === 'update'
  const { browser, page } = await open(url, { init: update ? () => {
    const state = { phase: 'available', version: '9.0.0' }
    globalThis.dshDesktop = { protocolVersion: 1, updates: { status: async () => state, open: async () => {}, subscribe: cb => { setTimeout(() => cb(state), 0); return () => {} } } }
  } : undefined })
  try {
    if (mode === 'empty' || mode === 'update') await shot(page, `ref-${mode}`)
    if (mode === 'picker') {
      await page.locator('main, [class*="center"]').getByText('notes', { exact: true }).first().click()
      await page.waitForTimeout(800)
      await shot(page, 'ref-picker')
    }
    if (mode === 'settings') {
      await page.getByRole('button', { name: 'More', exact: true }).last().click()
      await page.waitForTimeout(400)
      await page.getByText('Settings', { exact: true }).first().click()
      await page.waitForTimeout(800)
      await page.getByRole('dialog').getByText('Models', { exact: true }).first().click()
      await page.waitForTimeout(1200)
      await shot(page, 'ref-settings')
    }
    if (mode === 'main') { await openSession(page, 'notes', 'Weekly notes summary'); await shot(page, 'ref-main') }
    if (mode === 'korean') {
      await openSession(page, 'Ungrouped', /^README를 정리해줘/)
      const reasoning = page.getByText(/^Thought|^Thinking|^Reasoning/).first()
      if (await reasoning.count()) { await reasoning.click(); await page.waitForTimeout(500) }
      await shot(page, 'ref-korean')
    }
    if (mode === 'english') { await openSession(page, 'Ungrouped', /^#tool loopback_command/); await shot(page, 'ref-english') }
    if (mode === 'code') { await openSession(page, 'Ungrouped', /^Highlight check/); await shot(page, 'ref-code') }
  } catch (e) { console.log(mode, 'FAILED', String(e).slice(0, 300)) }
  await browser.close()
}
