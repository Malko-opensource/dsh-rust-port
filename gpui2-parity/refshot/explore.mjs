import { open, dump } from './lib.mjs'
const [url, sel] = process.argv.slice(2)
const { browser, page } = await open(url)
console.log(await page.evaluate(() => getComputedStyle(document.body).fontFamily))
console.log(await dump(page, sel ?? 'body'))
await browser.close()
