import { createRequire } from 'node:module'
const require = createRequire(process.env.ORIG + '/apps/web/package.json')
const { chromium } = require('playwright')
export async function open(url, { lang = 'en-US', scale = 2, init } = {}) {
  const browser = await chromium.launch({ channel: 'chrome', headless: true })
  const ctx = await browser.newContext({ viewport: { width: 1180, height: 761 }, deviceScaleFactor: scale, locale: lang, colorScheme: 'light' })
  if (init) await ctx.addInitScript(init)
  const page = await ctx.newPage()
  page.on('console', m => { if (m.type() === 'error') console.log('console:', m.text().slice(0, 160)) })
  page.on('pageerror', e => console.log('pageerror:', String(e).slice(0, 160)))
  await page.goto(url)
  await page.waitForTimeout(4000)
  const cont = page.getByRole('button', { name: 'Continue' })
  if (await cont.count()) { await cont.first().click(); await page.waitForTimeout(500) }
  return { browser, page }
}
// Compact style dump: for each visible element with own text or a role, its box and key styles.
export async function dump(page, rootSel, max = 400) {
  return page.evaluate(([rootSel, max]) => {
    const root = document.querySelector(rootSel) ?? document.body
    const out = []
    const walk = el => {
      if (out.length >= max) return
      const r = el.getBoundingClientRect()
      const cs = getComputedStyle(el)
      const own = [...el.childNodes].filter(n => n.nodeType === 3).map(n => n.textContent.trim()).join(' ').slice(0, 40)
      const tag = el.tagName.toLowerCase()
      const cls = (typeof el.className === 'string' ? el.className : '').split(/\s+/).filter(Boolean).map(c => c.replace(/_[A-Za-z0-9-]{5,}$/, '')).join('.').slice(0, 40)
      if (r.width > 0 && r.height > 0 && cs.display !== 'none' && cs.visibility !== 'hidden') if (own || el.getAttribute('role') || tag === 'svg' || tag === 'button' || tag === 'input' || tag === 'textarea' || cs.backgroundColor !== 'rgba(0, 0, 0, 0)' || cs.borderTopWidth !== '0px' || cs.borderBottomWidth !== '0px' || cs.borderRightWidth !== '0px') {
        out.push(`${tag}.${cls}${el.getAttribute('role') ? '[' + el.getAttribute('role') + ']' : ''} ${Math.round(r.x)},${Math.round(r.y)} ${Math.round(r.width)}x${Math.round(r.height)} font=${cs.fontSize}/${cs.lineHeight}/${cs.fontWeight} color=${cs.color} bg=${cs.backgroundColor} pad=${cs.padding} radius=${cs.borderRadius} border=${cs.borderTopWidth} ${cs.borderTopColor}|${cs.borderRightWidth} ${cs.borderRightColor}|${cs.borderBottomWidth} ${cs.borderBottomColor} gap=${cs.gap} "${own}"`)
      }
      if (tag !== 'svg' && cs.display !== 'none') for (const c of el.children) walk(c)
    }
    walk(root)
    return out.join('\n')
  }, [rootSel, max])
}
