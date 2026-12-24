// Run from frontend with npm run dossier. Everything rendered is local.
// External links remain clickable in the PDF but never load during rendering.
import { readFile } from 'node:fs/promises'
import { resolve, relative, sep, dirname } from 'node:path'
import { marked } from 'marked'
import { parse } from 'csv-parse/sync'
import { chromium } from '@playwright/test'
import { dataUri, escapeHtml as escape, fontCSS, logo, waitForPrint } from './publication.mjs'
import { geometry, interval, trials } from './figures.mjs'

const root = resolve('..')
const research = resolve('../docs/research')
const project = 'https://github.com/SanTiwari07/PocketFit'
const css = fontCSS + (await readFile('scripts/dossier.css', 'utf8'))
const register = parse(await readFile(resolve(research, 'source-register.csv'), 'utf8'), {
  columns: true,
  skip_empty_lines: true,
})
const files = [
  ['Decision', 'product-differentiation-and-upgrade-decisions'],
  ['Market', 'problem-user-research'],
  ['Market', 'competitor-and-prior-art-audit'],
  ['Event', 'hackathon-rules-and-compliance'],
  ['Event', 'sponsor-and-judging-intelligence'],
  ['Measurement', 'body-and-garment-measurement'],
  ['Measurement', 'reference-object-specifications'],
  ['Measurement', 'computer-vision-and-calibration'],
  ['Measurement', 'fit-engine-and-uncertainty'],
  ['Engineering', 'model-stack-and-free-infrastructure'],
  ['Engineering', 'clothsy-api-contract'],
  ['Engineering', 'privacy-consent-and-licensing'],
  ['Evaluation', 'evaluation-methodology'],
  ['Release', 'judge-stress-test'],
  ['Release', 'assumptions-and-open-questions'],
]
const localHref = (file, href) => {
  if (href.startsWith('https://') || href.startsWith('#')) return href
  const [target, fragment] = href.split('#')
  const path = relative(root, resolve(dirname(file), decodeURIComponent(target)))
  if (path.startsWith('..')) throw Error('Invalid local link ' + href)
  return (
    project +
    (target.endsWith('/') ? '/tree/main/' : '/blob/main/') +
    path.split(sep).map(encodeURIComponent).join('/') +
    (fragment ? '#' + fragment : '')
  )
}
async function sections(file, label) {
  const source = await readFile(file, 'utf8')
  return source.split('<!-- page -->').map((part) => {
    const title = part.match(/^# (.+)$/m)?.[1]?.trim()
    if (!title) throw Error('Missing title in ' + file)
    const body = marked
      .parse(part.trim(), { gfm: true })
      .replace(/href="([^"]+)"/g, (_, url) => 'href="' + localHref(file, url) + '"')
      .replace(/(<a )([^>]+>)([A-Z]\d+)(<\/a>)/g, '$1class="cite" $2$3$4')
      .replace('<!-- geometry -->', geometry)
      .replace('<!-- interval -->', interval)
      .replace('<!-- trials -->', trials)
    return { title, label, body }
  })
}

const chapters = []
for (const [area, file] of files) {
  chapters.push(...(await sections(resolve(research, file + '.md'), area)))
  if (file === 'model-stack-and-free-infrastructure') {
    chapters.push({
      label: 'Engineering',
      title: 'Where the preview branches off',
      body: `<h1>Where the preview branches off</h1>
        <p>Scanning and fit run on the same Rust service. The client can use either without a portrait. Only an explicit, authorized style request reaches the provider.</p>
        <img class="diagram" alt="Separate scan, fit and consented preview flows" src="${await dataUri('../docs/submission/architecture-diagram.svg')}">
        <h2>Allocate before sending</h2>
        <p>The advertised 100 credits are a planning ceiling. The <a href="${project}/blob/main/backend/src/quota.rs">local ledger</a> reserves 5 for smoke tests, 25 for development, 10 for evaluation, 15 for the demo, 30 for judging and 15 for contingencies. The gateway checks the actual key balance and holds uncertain outcomes. One host owns the ledger.</p>
        <p class="inset"><b>Current record</b> · Zero external jobs. The key, its scope and its remaining balance are unverified. A local demo spends zero credits.</p>`,
    })
  }
}
const author = 'Sanskar Tiwari and Shambhavi Patil'
const cover = {
  label: 'Research dossier',
  className: 'title-page',
  title: 'PocketFit',
  body: `
  <h1>See the look.<br><i>Check the fit.</i></h1>
  <p class="intro">A field guide to comparing a flat garment with the one you already wear. Research, engineering and early evidence for PocketFit.</p>
  <figure class="hero">
    <img src="${await dataUri('public/samples/camp.webp')}" alt="Rust camp shirt">
    <img src="${await dataUri('public/samples/stripe.webp')}" alt="Navy striped tee">
    <figcaption>Two fictional garments used in the working demo. Physical measurements are still to be tested.</figcaption>
  </figure>
  <div class="byline"><div><b>Team Peach</b>${author}</div><div><b>HackTheFashion Global ’26</b>Try-On Commerce</div></div>`,
}
const summary = {
  label: 'Executive summary',
  title: 'A second opinion at the stall',
  body: `
  <h1>A second opinion at the stall</h1>
  <p>A shirt is on the table, the size tag is unfamiliar and the seller has no changing room. A useful tool should help its owner choose between two actual shirts, including when the best next move is to ask for a tape.</p>
  <h2>What a shopper can do now</h2>
  <p>Save a favourite shirt’s flat width, or enter body measurements. Set a verified rectangle beside a top or jacket. Review its corners, seams and crop. The scanner estimates a width and a margin. Edit a point or replace one measurement, compare results and save two finds on this device.</p>
  <div class="inset"><b>Decision</b> · Keep measurement and style independent. A shopper can inspect a width difference. A generated image cannot establish how much room a shirt will leave.</div>
  <h2>What the build shows</h2>
  <table><thead><tr><th>Question</th><th>Answer on 21 December 2026</th></tr></thead><tbody>
    <tr><td>Does it run?</td><td>Rust and React run together locally. The test route uses fictional garments, independent measurements and a labelled demo.</td></tr>
    <tr><td>How accurate?</td><td>38 of 72 fresh simulated chest widths met the 2 cm check. Seven missed and 27 had no reading. A physical study has yet to begin.</td></tr>
    <tr><td>What is original?</td><td>Inspectable calibration, uncertainty and a comparison with a familiar garment in one shopping decision. Separate parts have prior art.</td></tr>
    <tr><td>Ready to enter?</td><td>Partially ready. The live sponsor gate, approved footage, eligibility and free judge access still need verification.</td></tr>
  </tbody></table>
  <h2>How to read the evidence</h2>
  <p>Verified refers to a source. Tested refers to a recorded run. Inferences and hypotheses need further evidence. Source IDs link to the underlying material. The <a href="${project}/blob/main/docs/research/source-register.csv">source register</a> gives dates, limitations and the action taken for each claim.</p>
  <p><a href="${project}">Source and setup</a> · <a href="${project}/tree/main/evaluation">Evaluation record</a> · <a href="${project}/tree/main/docs/submission">Judge materials</a></p>`,
}
const sources = []
for (let i = 0; i < register.length; i += 12) {
  const entries = register.slice(i, i + 12)
  const title = 'Sources · ' + entries[0].id + ' to ' + entries.at(-1).id
  sources.push({
    label: 'Evidence register',
    className: 'sources',
    title,
    body: `<h1>${title}</h1>
    <p class="detail">Accessed 21 December 2026 UTC. Select a title to open the source. The date below each title is the publication date, edition or update status where known.</p>
    <table><thead><tr><th>ID</th><th>Title and edition</th><th>What it supports and where it stops</th></tr></thead>
    <tbody>${entries
      .map(
        (r) => `<tr><td>${escape(r.id)}</td>
      <td><a href="${escape(r.url)}">${escape(r.title)}</a><small>${escape(r.publication_or_edition)} · ${escape(r.evidence)}</small></td>
      <td>${escape(r.claim)}<small>${escape(r.caveat)}</small></td></tr>`,
      )
      .join('')}</tbody></table>`,
  })
}
const pad = (n) => String(n).padStart(2, '0')
const directory = {
  label: 'Reading guide',
  className: 'directory',
  title: 'Contents',
  body: `
  <h1>Contents</h1>
  <p>Open a chapter below. Each running title returns here.</p>
  <ol>${chapters.map((c, i) => `<li><a href="#sheet-${i + 4}"><span>${escape(c.title.replace('Decision record · ', ''))}</span><b>${pad(i + 4)}</b></a></li>`).join('')}</ol>
  <h2>Source notes</h2>
  <p><a href="#sheet-${4 + chapters.length}">${register.length} entries · pages ${4 + chapters.length} to ${3 + chapters.length + sources.length}</a>. For the action linked to each source, see the <a href="${project}/blob/main/docs/research/source-register.csv">complete register</a>.</p>`,
}
const sheets = [cover, summary, directory, ...chapters, ...sources]
const pitch = await sections(resolve('../docs/submission/one-page-pitch.md'), 'One-page pitch')
pitch[0].className = 'pitch'

async function publish(browser, pages, file, title) {
  const page = await browser.newPage({ viewport: { width: 1000, height: 1200 } })
  await page.route('**/*', (route) => route.abort())
  await page.emulateMedia({ media: 'print' })
  const body = pages
    .map(
      (s, i) => `<section id="sheet-${i + 1}" class="sheet ${s.className ?? ''}">
    <header><a href="${pages.length > 1 ? '#sheet-3' : project}" class="brand"><img src="${logo}" alt="">PocketFit</a><span>${escape(s.label)}</span></header>
    <article class="content">${s.body}</article>
    <footer><a href="${project}">Team Peach &nbsp; / &nbsp; PocketFit</a><span>21 December 2026 &nbsp; · &nbsp; ${pages.length > 1 ? 'Research dossier' : 'Try-On Commerce'} <b>${pad(i + 1)} / ${pad(pages.length)}</b></span></footer>
 </section>`,
    )
    .join('')
  await page.setContent(
    `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>${escape(title)}</title><style>${css}</style></head><body>${body}</body></html>`,
  )
  await waitForPrint(page)
  const sizes = await page.evaluate(() =>
    Array.from(document.querySelectorAll('.sheet'), (s, i) => {
      const article = s.querySelector('article')
      const limit = s.querySelector('footer').getBoundingClientRect().top - 18
      let size = parseFloat(getComputedStyle(article).fontSize)
      while (article.getBoundingClientRect().bottom > limit && size > 13.5) {
        size -= 0.125
        article.style.setProperty('--size', size + 'px')
      }
      const rightOverflow = [...article.querySelectorAll('table, svg, img, p, td, li')].some(
        (el) => el.getBoundingClientRect().right > article.getBoundingClientRect().right + 1,
      )
      if (
        article.getBoundingClientRect().bottom > limit ||
        article.scrollWidth > article.clientWidth + 1 ||
        rightOverflow
      )
        return {
          page: i + 1,
          vertical: Math.ceil(article.getBoundingClientRect().bottom - limit),
          right: article.scrollWidth - article.clientWidth,
          children: Array.from(article.children, (e) => e.nodeName + ' ' + e.offsetHeight),
        }
      return size
    }),
  )
  const issues = sizes.filter((v) => typeof v !== 'number')
  if (issues.length) throw Error('Publication overflow ' + JSON.stringify(issues))
  console.log(title, pages.length, 'pages with body sizes (px)', sizes.join(', '))
  await page.pdf({
    path: file,
    printBackground: true,
    preferCSSPageSize: true,
    tagged: true,
    outline: true,
  })
  await page.close()
}
const browser = await chromium.launch()
try {
  await publish(
    browser,
    sheets,
    resolve(research, 'PocketFit_Research_Dossier.pdf'),
    'PocketFit | Research dossier | Team Peach',
  )
  await publish(
    browser,
    pitch,
    resolve('../docs/submission/one-page-pitch.pdf'),
    'PocketFit | One-page pitch | Team Peach',
  )
} finally {
  await browser.close()
}
