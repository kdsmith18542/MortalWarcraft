import { useEffect, useState } from 'react'
import { MapContainer, Popup, Circle, CircleMarker, Tooltip } from 'react-leaflet'
import L from 'leaflet'
import apiClient from '../lib/apiClient'
import { PageHeader, Card, LoadingSkeleton } from '../components/ui'
import 'leaflet/dist/leaflet.css'

interface Stronghold {
  id: number; zone_id: number; point_name: string; location_x: number; location_y: number
  controlling_guild?: number; guild_name?: string; tax_rate?: number; owner_message?: string; control_duration?: number
}
interface Hotspot { zone_id: number; zone_name: string; x: number; y: number; death_count: number; time_range: string }

// Game world coordinates are yards: x runs south→north, y runs east→west.
// Plot them on a flat schematic plane (north up, east right) — never on a real-world map.
const toLatLng = (x: number, y: number): [number, number] => [x, -y]

export default function Map() {
  const [strongholds, setStrongholds] = useState<Stronghold[]>([])
  const [hotspots, setHotspots] = useState<Hotspot[]>([])
  const [loading, setLoading] = useState(true)
  const [showHotspots, setShowHotspots] = useState(true)
  const [showStrongholds, setShowStrongholds] = useState(true)

  useEffect(() => {
    Promise.all([
      apiClient.get('/territory/strongholds').then(r => setStrongholds(r.data.strongholds || [])).catch(() => {}),
      apiClient.get('/map/hotspots?range=24h').then(r => setHotspots(r.data.hotspots || [])).catch(() => {}),
    ]).finally(() => setLoading(false))
  }, [])

  const points: [number, number][] = [
    ...strongholds.map((s) => toLatLng(s.location_x, s.location_y)),
    ...hotspots.map((h) => toLatLng(h.x, h.y)),
  ]
  const bounds: L.LatLngBoundsExpression = points.length
    ? L.latLngBounds(points).pad(0.35)
    : [[-8000, -2000], [4000, 8000]]

  if (loading) {
    return (
      <div className="mw-page">
        <PageHeader eyebrow="Cartography" title="Territory Map" sub="Keeps, blood and borders." />
        <LoadingSkeleton rows={3} />
      </div>
    )
  }

  return (
    <div className="mw-page">
      <PageHeader
        eyebrow="Cartography"
        title="Territory Map"
        sub={`${strongholds.length} strongholds · ${hotspots.length} hotspots in the last 24h · schematic, north up`}
        actions={
          <div className="flex gap-2">
            {[
              { l: 'Keeps', v: showStrongholds, s: setShowStrongholds },
              { l: 'Blood', v: showHotspots, s: setShowHotspots },
            ].map((t) => (
              <button
                key={t.l}
                onClick={() => t.s(!t.v)}
                className={`px-3.5 py-2 rounded-lg text-xs font-bold tracking-wide border transition-all ${t.v ? 'text-mortal-gold border-mortal-gold/40 bg-mortal-gold/10' : 'text-mortal-faint border-white/10 bg-white/[0.02]'}`}
              >
                {t.v ? '●' : '○'} {t.l.toUpperCase()}
              </button>
            ))}
          </div>
        }
      />

      <Card className="overflow-hidden !p-0">
        <div style={{ height: '560px' }}>
          <MapContainer
            crs={L.CRS.Simple}
            bounds={bounds}
            minZoom={-6}
            maxZoom={-1}
            zoomSnap={0.25}
            attributionControl={false}
            style={{ height: '100%', width: '100%', background: 'radial-gradient(circle at 50% 40%, #151522 0%, #0a0a12 70%)' }}
            scrollWheelZoom
          >
            {showStrongholds && strongholds.map((s) => {
              const coords = toLatLng(s.location_x, s.location_y)
              const color = s.controlling_guild ? '#e8b64c' : '#6b7280'
              return (
                <CircleMarker key={s.id} center={coords} radius={11} pathOptions={{ color, fillColor: color, fillOpacity: 0.35, weight: 3 }}>
                  <Tooltip permanent direction="top" offset={[0, -10]} className="mw-map-label">{s.point_name}</Tooltip>
                  <Popup>
                    <div className="text-black">
                      <h3 className="font-bold mb-1">🏰 {s.point_name}</h3>
                      <p className="text-xs">{s.guild_name ? `<${s.guild_name}>` : 'Unclaimed'}</p>
                      {s.tax_rate ? <p className="text-xs">Tax {s.tax_rate}%</p> : null}
                    </div>
                  </Popup>
                </CircleMarker>
              )
            })}
            {showHotspots && hotspots.map((h, idx) => {
              const coords = toLatLng(h.x, h.y)
              const intensity = Math.min(h.death_count / 10, 1)
              return (
                <Circle key={idx} center={coords} radius={250 * (1 + intensity)} pathOptions={{ color: '#ef4444', fillColor: '#ef4444', fillOpacity: 0.25 * intensity + 0.08 }}>
                  <Popup>
                    <div className="text-black">
                      <h3 className="font-bold mb-1">🩸 PvP Hotspot</h3>
                      <p className="text-xs">{h.zone_name} · {h.death_count} deaths · {h.time_range}</p>
                    </div>
                  </Popup>
                </Circle>
              )
            })}
          </MapContainer>
        </div>
      </Card>

      <div className="mt-4 grid grid-cols-1 md:grid-cols-2 gap-4">
        <Card className="p-4">
          <h3 className="font-display font-bold text-white mb-2 text-sm">Legend</h3>
          <div className="space-y-1.5 text-xs text-mortal-muted">
            <div className="flex items-center gap-2"><span className="w-3 h-3 rounded-full bg-mortal-gold" /> Gold ring — guild-held keep</div>
            <div className="flex items-center gap-2"><span className="w-3 h-3 rounded-full bg-gray-500" /> Grey ring — unclaimed</div>
            <div className="flex items-center gap-2"><span className="w-3 h-3 rounded-full bg-red-500/70" /> Red bloom — recent blood</div>
          </div>
        </Card>
        <Card className="p-4">
          <h3 className="font-display font-bold text-white mb-2 text-sm">Strongholds ({strongholds.length})</h3>
          <div className="max-h-28 overflow-auto space-y-1 text-xs">
            {strongholds.length === 0 && <span className="text-mortal-faint">No strongholds reported.</span>}
            {strongholds.slice(0, 12).map((s) => (
              <div key={s.id} className="flex justify-between gap-2 py-1 border-b border-white/5 last:border-0">
                <span className="text-white truncate">🏰 {s.point_name}</span>
                <span className="text-mortal-muted shrink-0">{s.guild_name ? `<${s.guild_name}>` : 'Unclaimed'}</span>
              </div>
            ))}
          </div>
        </Card>
      </div>
    </div>
  )
}
