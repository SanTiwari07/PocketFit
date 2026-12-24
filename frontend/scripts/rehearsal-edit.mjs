import { execFileSync } from 'node:child_process'
import { mkdir, writeFile } from 'node:fs/promises'
import { resolve, dirname } from 'node:path'
import { chromium } from '@playwright/test'
import {
  escapeHtml as html,
  fontCSS,
  logo,
  forest,
  paper,
  ink,
  waitForPrint,
} from './publication.mjs'

const run = (command, parameters) =>
  execFileSync(command, parameters, { windowsHide: true, encoding: 'utf8' })
const duration = (file) =>
  Number(
    run('ffprobe', [
      '-v',
      'error',
      '-show_entries',
      'format=duration',
      '-of',
      'default=noprint_wrappers=1:nokey=1',
      file,
    ]),
  )
const design = `<style>${fontCSS}
body{margin:0;background:${paper};color:${ink};font:500 34px/1.4 'DM Sans';letter-spacing:-.4px}
header,footer,.info{position:absolute;left:118px;width:940px}
header,footer{display:flex;align-items:center;gap:19px}
header{top:78px;font:600 55px/1 'Newsreader';letter-spacing:-2px}
header span{padding-top:12px}header img{width:69px;height:69px}
.info{top:228px;height:594px;display:flex;flex-direction:column;justify-content:center}
b{color:${forest};text-transform:uppercase;font-size:25px;letter-spacing:3px}
h1{font:440 102px/.99 'Newsreader';letter-spacing:-3.7px;margin:42px 0 27px}
i{font-weight:400;color:${forest}}
p{font-size:37px;line-height:1.35;font-weight:425;letter-spacing:-.3px;max-width:885px;margin:0}
aside{position:absolute;right:0;top:0;width:758px;height:1080px;background:${forest}}
aside:before{content:"";position:absolute;inset:49px 142px;border-radius:28px;border:5px solid #b5c9bc;background:#fff;box-shadow:0 16px 32px #002d2066}
footer{bottom:80px;color:#475a4f;font-size:26px;justify-content:space-between;border-top:2px solid #b7c1b9;padding-top:24px}
footer strong{color:${forest};font-weight:750}
progress{appearance:none;position:absolute;width:940px;height:4px;bottom:140px;left:118px}
progress::-webkit-progress-bar{background:#dadfd7}progress::-webkit-progress-value{background:${forest}}
</style>`

export async function compose(raw, cues, chapters) {
  const rawTime = duration(raw)
  if (!Number.isFinite(rawTime) || rawTime < 120 || rawTime * 1000 < cues.at(-1) + 1500)
    throw Error('Review raw duration and cues ' + rawTime)
  // Omit the blank startup frames and any paused frames during recorder teardown.
  const start = 0.32
  const seconds = Math.min(rawTime, cues.at(-1) / 1000 + 6.6) - start
  if (seconds >= 179) throw Error('Check final cut duration')
  cues = cues.map((t) => Math.max(0, t - start * 1000))
  const dir = dirname(raw)
  const browser = await chromium.launch()
  const frames = []
  try {
    const page = await browser.newPage({ viewport: { width: 1920, height: 1080 } })
    for (const [i, scene] of chapters.entries()) {
      const pic = 'panel-' + String(i + 1).padStart(2, '0') + '.png'
      const [line1, line2] = html(scene.title).split('\n')
      await page.setContent(`<!doctype html><meta charset="utf-8">${design}
        <header><img src="${logo}"><span>PocketFit</span></header>
        <main class="info"><b>${html(scene.section)}</b><h1>${line1}<br><i>${line2}</i></h1>
        <p>${html(scene.note)}</p></main><aside></aside><progress value="${i + 1}" max="${chapters.length}"></progress>
        <footer><strong>Team Peach</strong><span>Synthetic inputs &nbsp; / &nbsp; Local rehearsal</span></footer>`)
      await waitForPrint(page)
      const fit = await page.evaluate(
        () =>
          document.querySelector('p').getBoundingClientRect().bottom < 902 &&
          document.querySelector('h1').offsetHeight < 220,
      )
      if (!fit) throw Error('Panel text is too big on ' + scene.section)
      await page.screenshot({ path: resolve(dir, pic) })
      const end = cues[i + 1] ?? seconds * 1000 + 150
      frames.push("file '" + pic + "'\nduration " + ((end - cues[i]) / 1000).toFixed(3))
      if (i === chapters.length - 1) frames.push("file '" + pic + "'")
    }
  } finally {
    await browser.close()
  }
  const list = resolve(dir, 'panels.ffconcat')
  await writeFile(list, 'ffconcat version 1.0\n' + frames.join('\n') + '\n')
  const exports = resolve('../docs/film/exports')
  await mkdir(exports, { recursive: true })
  const target = resolve(exports, 'PocketFit-Rehearsal.mp4')
  run('ffmpeg', [
    '-hide_banner',
    '-loglevel',
    'error',
    '-y',
    '-f',
    'concat',
    '-safe',
    '0',
    '-i',
    list,
    '-ss',
    String(start),
    '-i',
    raw,
    '-t',
    String(seconds),
    '-filter_complex',
    '[0:v]fps=25[bg];[1:v]scale=436:944:flags=lanczos,setsar=1[phone];[bg][phone]overlay=x=1322:y=68:shortest=1,format=yuv420p[out]',
    '-map',
    '[out]',
    '-an',
    '-c:v',
    'libx264',
    '-crf',
    '17',
    '-preset',
    'fast',
    '-movflags',
    '+faststart',
    target,
  ])
  if (Math.abs(duration(target) - seconds) > 0.3) throw Error('Incomplete export')
  run('ffmpeg', ['-v', 'error', '-xerror', '-i', target, '-f', 'null', '-'])
  const stamp = (ms) => new Date(Math.round(ms)).toISOString().slice(11, 23)
  const captions = chapters.map(
    (c, i) =>
      stamp(cues[i]) +
      ' --> ' +
      stamp(cues[i + 1] ?? duration(target) * 1000) +
      '\n' +
      c.title.replace('\n', ' ') +
      '\n' +
      c.note,
  )
  await writeFile(
    resolve(exports, 'PocketFit-Rehearsal.vtt'),
    'WEBVTT\n\n' + captions.join('\n\n') + '\n',
  )
  console.log(target, duration(target).toFixed(2), 'seconds, decoded')
}
