import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { resolve, basename } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { button, inDemo, mobile, open, phone, settled } from './demo-server.mjs'
import { compose } from './rehearsal-edit.mjs'

const check = process.argv.includes('--dry-run')
const edit = process.argv.includes('--edit')
const out = resolve('../docs/film/recordings')
const chapters = JSON.parse(await readFile('../docs/film/assets/captions.json', 'utf8'))
const manifest = resolve(out, 'rehearsal.json')
await mkdir(out, { recursive: true })
if (edit) {
  const { file, cues } = JSON.parse(await readFile(manifest, 'utf8'))
  if (file !== basename(file) || !file.endsWith('.webm')) throw Error('Invalid recording')
  await compose(resolve(out, file), cues, chapters)
} else {
  await inDemo(async (browser) => {
    const context = await browser.newContext({
      ...mobile,
      ...(check ? {} : { recordVideo: { dir: out, size: phone } }),
    })
    const cues = []
    const zero = performance.now()
    const p = await context.newPage()
    const raw = p.video()
    const fail = []
    p.on('pageerror', (e) => fail.push(e.message))
    p.on('request', (r) => {
      if (new URL(r.url()).hostname !== '127.0.0.1' && r.url().startsWith('http'))
        fail.push('External request')
      if (r.url().endsWith('/api/tryon') && r.postData()?.includes('name="person"'))
        fail.push('Unexpected portrait')
    })
    const cue = async (at) => {
      const next = chapters[cues.length]
      const wait = at * 1000 - (performance.now() - zero)
      if (!check && wait > 0) await delay(wait)
      const t = cues.length ? Math.round(performance.now() - zero) : 0
      console.log(t, next.section, await p.locator('h1').first().textContent())
      cues.push(t)
    }
    const pause = (ms = 700) => delay(check ? 65 : ms)
    const b = (name) => button(p, name)
    const field = (name) => p.getByRole('textbox', { name, exact: true })
    const centre = async (el) => {
      await el.evaluate(
        (e, smooth) =>
          e.scrollIntoView({ block: 'center', behavior: smooth ? 'smooth' : 'instant' }),
        !check,
      )
      await pause(900)
    }
    const top = async () => {
      await p.evaluate(
        (s) => window.scrollTo({ top: 0, behavior: s ? 'smooth' : 'instant' }),
        !check,
      )
      await pause(950)
    }
    const tap = async (name) => {
      await b(name).click()
      await pause(650)
    }
    const route = async (name) => {
      await p.waitForURL('**/#' + name)
      await settled(p)
    }
    const fill = async (el, word) => {
      await el.fill('')
      await el.pressSequentially(word, { delay: check ? 5 : 110 })
      await el.blur()
      await pause(700)
    }
    const upload = async (name) => {
      const select = p.getByLabel('Scale reference')
      await centre(select)
      await select.selectOption('target')
      await pause(name === 'camp' ? 2300 : 800)
      await p.locator('input[type=file]').setInputFiles('public/samples/' + name + '-scan.jpg')
      await b('Measure garment').waitFor()
      await pause(600)
      await centre(p.getByRole('checkbox'))
    }
    const scan = async () => {
      await p.getByRole('checkbox').check()
      await pause(1250)
      await tap('Measure garment')
      await route('edit')
      await top()
    }
    const review = async () => {
      const agree = p.getByRole('checkbox')
      await centre(agree)
      await agree.check()
      await pause(1000)
      await tap('Check fit')
      await route('result')
      await top()
      console.log('  Verdict', await p.locator('h1').first().textContent())
    }
    const save = async (name, stall) => {
      await top()
      await tap('Save to closet')
      await fill(p.getByLabel('Item name'), name)
      await fill(p.getByLabel('Price or note'), stall)
      await p
        .getByRole('dialog')
        .getByRole('checkbox', { name: /garment cutout/ })
        .check()
      await pause(900)
      await tap('Save item')
      await route('closet')
      await top()
    }
    try {
      await open(p)
      await cue(0)
      await pause(3800)
      await tap('Scan a garment')
      await route('setup')
      await cue(9)
      await tap('A favourite top')
      await centre(field('Flat chest width'))
      await fill(field('Flat chest width'), '52')
      await cue(19)
      await centre(p.getByRole('checkbox').first())
      await p.getByRole('checkbox').first().check()
      await pause(1800)
      await p.getByRole('checkbox').last().check()
      await pause(1300)
      await tap('Save & scan')
      await route('scan')
      await cue(28)
      await pause(2200)
      await upload('camp')
      await cue(37)
      await pause(2700)
      await scan()
      await cue(46)
      await tap('Reference')
      await pause(4300)
      await tap('Garment')
      await cue(55)
      await tap('Nudge right')
      await pause(1500)
      await centre(b('Apply changes'))
      await tap('Apply changes')
      await b('Check fit').waitFor()
      await review()
      await cue(66)
      await pause(2700)
      await centre(p.locator('details').filter({ hasText: /chest/i }).first())
      console.log(
        '  Reason',
        (await p.locator('details').filter({ hasText: /chest/i }).first().innerText()).slice(
          0,
          380,
        ),
      )
      await pause(3300)
      await top()
      await cue(75)
      await tap('Edit')
      await route('edit')
      await centre(field('Flat chest width'))
      await fill(field('Flat chest width'), '53')
      await p.getByText('Tape override').waitFor()
      await pause(1300)
      await review()
      await cue(85)
      await pause(2300)
      await centre(p.locator('details').filter({ hasText: /chest/i }).first())
      console.log(
        '  Reason',
        (await p.locator('details').filter({ hasText: /chest/i }).first().innerText()).slice(
          0,
          380,
        ),
      )
      await cue(95)
      await centre(b(/Style preview/))
      await tap(/Style preview/)
      await centre(p.locator('.tryon'))
      await pause(1200)
      await tap('Run demo preview')
      await p.getByText(/Demo complete/).waitFor()
      if (await p.locator('.preview-image').count()) throw Error('Unexpected image')
      await cue(106)
      await save('Camp shirt', 'Stall 2')
      await cue(117)
      await tap('New scan')
      await route('scan')
      await upload('stripe')
      await scan()
      await pause(2000)
      await review()
      await cue(130)
      await pause(2200)
      await save('Breton tee', 'Stall 9')
      await cue(142)
      await tap('Compare')
      await p.getByRole('table').waitFor()
      await pause(3000)
      await tap('Swap sides')
      await centre(p.getByRole('table'))
      await cue(151)
      await pause(3800)
      await top()
      await pause(2700)
      await tap('PocketFit home')
      await cue(161)
      await pause(6600)
      if (fail.length || chapters.length !== cues.length)
        throw Error(fail.join(', ') || 'Missing cue')
    } catch (e) {
      await p.screenshot({ path: resolve(out, 'troubleshoot.png') })
      throw e
    } finally {
      await context.close()
    }
    if (!check) {
      const file = basename(await raw.path())
      await writeFile(manifest, JSON.stringify({ file, cues }, null, 2) + '\n')
    }
  })
  if (!check) {
    const { file, cues } = JSON.parse(await readFile(manifest, 'utf8'))
    await compose(resolve(out, file), cues, chapters)
  }
}
