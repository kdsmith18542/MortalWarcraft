import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import apiClient from '../lib/apiClient'
import { PageHeader, Card, LoadingSkeleton, EmptyState, ErrorBox, LiveDot } from '../components/ui'

interface Siege {
  siege_id: number
  stronghold_id: number
  stronghold_name: string
  zone_id: number
  attacker_guild_id: number
  attacker_guild_name: string
  defender_guild_id: number
  defender_guild_name: string
  start_time: number
  end_time: number
  is_active: boolean
  lifecycle_stage: string
  attacker_count: number
  defender_count: number
  minimum_level: number
  minimum_standing: number
}

export default function Warfronts() {
  const [sieges, setSieges] = useState<Siege[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    fetchSieges()
    const interval = setInterval(fetchSieges, 30 * 1000)
    return () => clearInterval(interval)
  }, [])

  const fetchSieges = async () => {
    try {
      const res = await apiClient.get('/sieges/upcoming?limit=20')
      setSieges(res.data.sieges || [])
      setError(null)
    } catch (err: any) {
      setError(err.response?.data?.error || 'Failed to load sieges')
    } finally {
      setLoading(false)
    }
  }

  const formatTimeUntil = (startTime: number): string => {
    const diff = startTime - Math.floor(Date.now() / 1000)
    if (diff <= 0) return 'Started'
    const d = Math.floor(diff / 86400), h = Math.floor((diff % 86400) / 3600), m = Math.floor((diff % 3600) / 60), s = diff % 60
    if (d > 0) return `${d}d ${h}h`
    if (h > 0) return `${h}h ${m}m`
    if (m > 0) return `${m}m ${s}s`
    return `${s}s`
  }

  if (loading) {
    return (
      <div className="mw-page">
        <PageHeader eyebrow="Warfronts" title="Sieges" sub="Storm the keep or die on its walls." />
        <LoadingSkeleton rows={4} />
      </div>
    )
  }

  return (
    <div className="mw-page">
      <PageHeader
        eyebrow="Warfronts"
        title="Sieges"
        sub="Full-loot red zones. Auto-refreshes every 30 seconds."
        actions={<LiveDot live={sieges.some(s => s.is_active)} label={sieges.some(s => s.is_active) ? 'BATTLE LIVE' : 'MUSTERING'} />}
      />
      {error && <div className="mb-4"><ErrorBox message={error} retry={fetchSieges} /></div>}

      <div className="rounded-xl border border-amber-500/25 bg-amber-500/[0.06] p-4 mb-5 flex items-start gap-3">
        <span className="text-xl">⚠</span>
        <div className="text-sm">
          <span className="font-bold text-amber-300">Full Loot Zone. </span>
          <span className="text-gray-300">Everything you carry can drop on death. Bring allies, not valuables you can't lose.</span>
        </div>
      </div>

      {sieges.length === 0 ? (
        <EmptyState icon="⚔️" title="No sieges horned yet" sub="When guilds declare war, the horns sound here first. Check back soon." action={<Link to="/map" className="mw-btn-ghost">Survey the map</Link>} />
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
          {sieges.map((siege) => (
            <Card key={siege.siege_id} hover className={`overflow-hidden ${siege.is_active ? 'border-red-500/50 shadow-glow-red' : ''}`}>
              <div className={`h-1 ${siege.is_active ? 'bg-gradient-to-r from-red-600 to-orange-500' : siege.lifecycle_stage === 'signup' ? 'bg-gradient-to-r from-emerald-500 to-emerald-300' : 'bg-gradient-to-r from-mortal-golddeep to-mortal-gold'}`} />
              <div className="p-5">
                <div className="flex items-start justify-between gap-2 mb-3">
                  <div>
                    <h3 className="font-display text-lg font-bold text-white leading-tight">{siege.stronghold_name}</h3>
                    <div className="text-[11px] font-bold tracking-widest text-mortal-faint mt-0.5">ZONE {siege.zone_id}</div>
                  </div>
                  {siege.is_active
                    ? <span className="mw-chip text-white bg-red-600 border-red-400 animate-pulse-slow">● LIVE</span>
                    : <span className="mw-chip text-amber-200 border-amber-500/40 bg-amber-500/10">{siege.lifecycle_stage.replace('_', ' ').toUpperCase()}</span>}
                </div>

                <div className="rounded-lg bg-black/40 border border-white/5 p-3 mb-3 space-y-2 text-sm">
                  <div className="flex items-center gap-2">
                    <span className="w-2.5 h-2.5 rounded-full bg-red-500 shrink-0" />
                    <span className="text-red-300 font-semibold truncate">{siege.attacker_guild_name}</span>
                    <span className="ml-auto text-xs text-mortal-faint">{siege.attacker_count} ⚔</span>
                  </div>
                  <div className="text-center text-[10px] tracking-[0.3em] text-mortal-faint">— VS —</div>
                  <div className="flex items-center gap-2">
                    <span className="w-2.5 h-2.5 rounded-full bg-blue-500 shrink-0" />
                    <span className="text-blue-300 font-semibold truncate">{siege.defender_guild_name}</span>
                    <span className="ml-auto text-xs text-mortal-faint">{siege.defender_count} 🛡</span>
                  </div>
                </div>

                <div className="text-center rounded-lg bg-mortal-gold/[0.06] border border-mortal-gold/20 py-2.5 mb-3">
                  <div className={`font-display font-bold text-lg ${siege.is_active ? 'text-red-400' : 'text-gold-gradient'}`}>
                    {siege.is_active ? 'IN PROGRESS' : formatTimeUntil(siege.start_time)}
                  </div>
                  <div className="text-[11px] text-mortal-muted">{new Date(siege.start_time * 1000).toLocaleString()}</div>
                </div>

                <div className="flex gap-2">
                  <Link to={`/sieges/${siege.siege_id}`} className="mw-btn-gold flex-1 !py-2 !text-xs">View Details</Link>
                  {siege.stronghold_id > 0 && (
                    <Link to={`/map`} className="mw-btn-ghost flex-1 !py-2 !text-xs text-center">Stronghold</Link>
                  )}
                </div>
              </div>
            </Card>
          ))}
        </div>
      )}

      <div className="mt-6 text-center">
        <Link to="/wiki/guilds-strongholds-warfronts/sieges/how-to-join" className="text-sm text-mortal-gold hover:underline font-semibold">How to Join a Siege →</Link>
      </div>
    </div>
  )
}
