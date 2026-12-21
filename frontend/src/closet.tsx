import { ArrowRight, Bookmark, ChevronRight, Columns2, Plus, ScanLine, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { useApp } from './app-context'
import { Back, Modal, Notice, UnitSwitch } from './ui'
import { GarmentThumb } from './home'
import { compareZone, distance, verdicts, zoneNames, zones } from './model'
import type { SavedItem } from './model'
import { FitBreakdown, Verdict } from './result'
import { GeneratedImage } from './tryon'

function date(value: number) {
  return new Intl.DateTimeFormat('en', { day: 'numeric', month: 'short', year: 'numeric' }).format(
    value,
  )
}

export function Closet() {
  const { items, start, sample, go, unit } = useApp()
  return (
    <div className="content narrow">
      <div className="page-heading">
        <div>
          <h1>My closet</h1>
          <p>Saved on this device. Available offline.</p>
        </div>
        <div className="row actions">
          {items.length >= 2 && (
            <button className="btn secondary small" onClick={() => go('compare')}>
              <Columns2 />
              Compare
            </button>
          )}
          {items.length > 0 && (
            <button className="btn primary small" onClick={start}>
              <Plus />
              New scan
            </button>
          )}
        </div>
      </div>
      {items.length === 0 ? (
        <section className="empty">
          <div className="empty-art">
            <img src="/samples/stripe.webp" alt="" />
            <img src="/samples/camp.webp" alt="" />
            <Bookmark />
          </div>
          <h2>Save your first find</h2>
          <p>Keep a fit check, add a price or note and compare two garments when you’re ready.</p>
          <div className="row actions">
            <button className="btn primary" onClick={start}>
              <ScanLine />
              Scan a garment
            </button>
            <button className="btn secondary" onClick={() => sample('camp')}>
              Try a sample <ArrowRight />
            </button>
          </div>
        </section>
      ) : (
        <>
          <div className="closet-list">
            {items.map((item) => (
              <button key={item.id} className="closet-item" onClick={() => go(`item/${item.id}`)}>
                <GarmentThumb item={item} />
                <span className="closet-name">
                  <small>
                    {item.sample ? 'Sample · ' : ''}
                    {date(item.time)}
                  </small>
                  <b>{item.name}</b>
                  <small>
                    {item.note || distance(item.garment.measurements.chest, unit) + ' flat chest'}
                  </small>
                </span>
                <span className={'closet-status v-' + item.fit.verdict}>
                  {verdicts[item.fit.verdict]}
                </span>
                <ChevronRight />
              </button>
            ))}
          </div>
          {items.length === 1 && (
            <p className="inline fine">
              <Columns2 />
              Save a second item to compare measurements side by side.
            </p>
          )}
        </>
      )}
    </div>
  )
}

export function Item({ item }: { item: SavedItem }) {
  const { go, save, items, notify } = useApp()
  const [deleting, setDeleting] = useState(false)
  return (
    <div className="content reading">
      <Back onClick={() => go('closet')}>My closet</Back>
      <div className="saved-head">
        <GarmentThumb item={item} />
        <div>
          <h2>{item.name}</h2>
          <small>
            {item.sample ? 'Sample · ' : ''}
            {date(item.time)} · {item.garment.category}
          </small>
          {item.note && <p>{item.note}</p>}
        </div>
      </div>
      <Verdict fit={item.fit} />
      {item.preview && (
        <GeneratedImage src={item.preview} source="saved" fit={item.fit} kind={item.kind} />
      )}
      <p className="fine">
        This comparison uses the {item.kind === 'body' ? 'body measurements' : 'favourite garment'}{' '}
        from the day you saved it.
      </p>
      <FitBreakdown summary={item} />
      <div className="row between section">
        {items.length >= 2 && (
          <button className="btn secondary" onClick={() => go(`compare/${item.id}`)}>
            <Columns2 />
            Compare
          </button>
        )}
        <button className="link danger" onClick={() => setDeleting(true)}>
          <Trash2 />
          Delete item
        </button>
      </div>
      {deleting && (
        <Modal title="Delete this item?" close={() => setDeleting(false)}>
          <p>Delete {item.name} and its saved images from this device. This can’t be undone.</p>
          <div className="row end">
            <button className="btn secondary" onClick={() => setDeleting(false)}>
              Cancel
            </button>
            <button
              className="btn destructive"
              onClick={async () => {
                if (await save({ items: items.filter((i) => i.id !== item.id) })) {
                  go('closet', true)
                  notify('Item deleted.')
                }
              }}
            >
              Delete item
            </button>
          </div>
        </Modal>
      )}
    </div>
  )
}

export function Compare({ first }: { first?: string }) {
  const { items, unit, go } = useApp()
  const [ids, setIds] = useState(() => [
    first ?? items[0]?.id,
    items.find((i) => i.id !== first && i.id !== (first ?? items[0]?.id))?.id,
  ])
  const [left, right] = ids.map((id) => items.find((i) => i.id === id))
  if (!left || !right)
    return (
      <div className="content">
        <Back onClick={() => go('closet')}>My closet</Back>
        <Notice>Choose two saved items from your closet.</Notice>
      </div>
    )
  const differentProfiles =
    left.kind !== right.kind ||
    left.fit.zones.some((zone, i) => zone.baseline !== right.fit.zones[i]?.baseline)
  const chest = compareZone(left.garment, right.garment, 'chest')
  return (
    <div className="content compare-content">
      <Back onClick={() => go('closet')}>My closet</Back>
      <div className="page-heading">
        <h1>Compare finds</h1>
        <UnitSwitch />
      </div>
      <div className="pair">
        {[left, right].map((item, i) => (
          <div key={i} className="choice">
            <GarmentThumb item={item} />
            <select
              aria-label={i === 0 ? 'First saved item' : 'Second saved item'}
              value={item.id}
              onChange={(e) => {
                const next = [...ids]
                next[i] = e.target.value
                setIds(next)
              }}
            >
              {items.map((v, idx) => (
                <option key={v.id} value={v.id} disabled={v.id === ids[1 - i]}>
                  {idx + 1}. {v.name}
                </option>
              ))}
            </select>
            <b>{verdicts[item.fit.verdict]}</b>
            <small>
              {item.sample ? 'Sample · ' : ''}
              {item.note || date(item.time)}
            </small>
          </div>
        ))}
      </div>
      {differentProfiles && (
        <Notice>
          These verdicts use different measurements for the shopper. Compare the garments directly
          below.
        </Notice>
      )}
      {chest?.overlap && (
        <Notice>The chest ranges overlap. A tape check can help you tell which is wider.</Notice>
      )}
      <table className="compare-table">
        <caption>Flat garment measurements</caption>
        <thead>
          <tr>
            <th scope="col">Area</th>
            <th scope="col">{left.name}</th>
            <th scope="col">{right.name}</th>
          </tr>
        </thead>
        <tbody>
          {zones.map((zone) => {
            const a = left.garment.measurements[zone],
              b = right.garment.measurements[zone]
            const change = compareZone(left.garment, right.garment, zone)
            return (
              <tr key={zone}>
                <th scope="row">{zoneNames[zone]}</th>
                <td>{distance(a, unit)}</td>
                <td>
                  {distance(b, unit)}
                  {change && (
                    <small>
                      {change.difference > 0 ? '+' : ''}
                      {distance(change.difference, unit)}
                    </small>
                  )}
                  {change?.margin != null && <small>± {distance(change.margin, unit)}</small>}
                </td>
              </tr>
            )
          })}
        </tbody>
      </table>
      <p className="fine">
        Differences show the second item minus the first. The ± margin adds both estimates of error.
        Each verdict uses the original saved profile.
      </p>
      <button className="link" onClick={() => setIds([right.id, left.id])}>
        Swap sides <ArrowRight />
      </button>
    </div>
  )
}
