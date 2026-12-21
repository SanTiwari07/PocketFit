const display = (
  body,
  h,
  caption,
) => `<figure><svg viewBox="0 0 680 ${h}" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="${caption}">
  <rect width="680" height="${h}" rx="8" fill="#edf2eb"/>${body}</svg><figcaption>${caption}</figcaption></figure>`

export const geometry = display(
  `
  <text x="22" y="28" class="label">IMAGE · PX</text><text x="405" y="28" class="label">REFERENCE PLANE · CM</text>
  <g fill="#fffef9" stroke="#115642" stroke-width="2.4" stroke-linejoin="round">
    <path d="M46 73 233 49 269 129 31 153Z"/><rect x="422" y="49" width="162" height="108"/>
    <path d="M302 103h72m-12-9 12 9-12 9" fill="none"/>
  </g>
  <g fill="#115642">${[
    [46, 73],
    [233, 49],
    [269, 129],
    [31, 153],
    [422, 49],
    [584, 49],
    [584, 157],
    [422, 157],
  ]
    .map(([x, y]) => `<circle cx="${x}" cy="${y}" r="4"/>`)
    .join('')}</g>
  <text x="78" y="108">visible corners</text><text x="332" y="88" class="label">T</text>
  <text x="503" y="108" text-anchor="middle">15 × 10 cm</text>
  <text x="503" y="178" text-anchor="middle" class="sub">long edge first</text>
  <text x="600" y="107" class="sub">10 cm</text>
  <text x="150" y="178" class="sub" text-anchor="middle">four ordered points</text>
`,
  192,
  'A known rectangle gives distances only on the surface that contains it.',
)

export const interval = display(
  `
  <text x="20" y="26" class="label">CHEST EASE · CM</text><text x="648" y="26" text-anchor="end" class="label">Preferred 8 to 14</text>
  <rect x="317" y="39" width="255" height="83" fill="#cee4d4"/>
  <path d="M147 129H657" stroke="#637468" stroke-width="1.2"/>
  ${[4, 6, 8, 10, 12, 14, 16].map((n, i) => `<path d="M${147 + i * 85} 126v7" stroke="#637468"/><text x="${147 + i * 85}" y="150" text-anchor="middle">${n}</text>`).join('')}
  <text x="20" y="65">Recheck</text><text x="20" y="106">Within</text>
  <path d="M232 61H402m0-6v12m-170 0v-12" stroke="#915b17" stroke-width="4"/>
  <path d="M359.5 101H529.5m0-6v12m-170 0v-12" stroke="#115642" stroke-width="4"/>
  <circle r="6" cx="317" cy="61" fill="#915b17"/><circle r="6" cx="444.5" cy="101" fill="#115642"/>
  <text x="414" y="66">6–10</text><text x="542" y="106">9–13</text>
`,
  164,
  'A range that crosses a boundary needs another reading, even when the midpoint looks acceptable.',
)

export const trials = display(
  `
  <text x="22" y="29" class="label">FLAT CHEST WIDTH · 72 SIMULATED VIEWS</text>
  <rect x="24" y="48" width="332.5" height="37" fill="#115642"/>
  <rect x="356.5" y="48" width="61.25" height="37" fill="#a8681b"/>
  <rect x="417.75" y="48" width="236.25" height="37" fill="#c9d3cf"/>
  <path d="M356.5 48v37M417.75 48v37" stroke="#edf2eb" stroke-width="3"/>
  ${[
    [24, '#115642', '38 within 2 cm'],
    [243, '#a8681b', '7 over 2 cm'],
    [460, '#a5b7ae', '27 no reading'],
  ]
    .map(
      ([x, c, t]) =>
        `<rect x="${x}" y="107" width="11" height="11" rx="2" fill="${c}"/><text x="${x + 19}" y="118">${t}</text>`,
    )
    .join('')}
`,
  137,
  'Complete denominator for the fresh set. Mean errors alone would hide the missing readings.',
)
