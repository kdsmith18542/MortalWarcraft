import { useEffect, useState } from 'react'
import apiClient from '../lib/apiClient'
import { PageHeader, Card, CardHeader, LoadingSkeleton, EmptyState, ErrorBox } from '../components/ui'

interface Kill {
  id: number
  killer_name: string
  killer_guild?: string
  victim_name: string
  victim_guild?: string
  zone_id?: number
  zone_name?: string
  loot_value: number
  notoriety: number
  is_zerg: boolean
  kill_time: string
}

export default function Killboard() {
  const [kills, setKills] = useState<Kill[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [selectedKill, setSelectedKill] = useState<Kill | null>(null)

  useEffect(() => { fetchKills() }, [])

  const fetchKills = async () => {
    try {
      const res = await apiClient.get('/killboard/recent?limit=50')
      setKills(res.data.kills || [])
      setError(null)
    } catch (err: any) {
      setError(err.response?.data?.error || 'Failed to load killboard')
    } finally {
      setLoading(false)
    }
  }

  const formatGold = (copper: number) => {
    const gold = Math.floor(copper / 10000)
    const silver = Math.floor((copper % 10000) / 100)
    const c = copper % 100
    return `${gold}g ${silver}s ${c}c`
  }

  if (loading) {
    return (
      <div className="mw-page">
        <PageHeader eyebrow="Blood Ledger" title="Killboard" sub="Every fall, every fortune — written in blood and gold." />
        <LoadingSkeleton rows={5} />
      </div>
    )
  }

  return (
    <div className="mw-page">
      <PageHeader
        eyebrow="Blood Ledger"
        title="Killboard"
        sub="Full-loot justice. Zergs marked in red, legends in gold."
        actions={<button onClick={fetchKills} className="mw-btn-ghost !py-2 text-xs">↻ Refresh</button>}
      />
      {error && <div className="mb-4"><ErrorBox message={error} retry={fetchKills} /></div>}

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        <div className="lg:col-span-2">
          <Card>
            <CardHeader title="Recent Kills" sub={`${kills.length} recorded`} right={<span className="mw-chip text-red-300 border-red-500/30 bg-red-500/10">● LIVE</span>} />
            <div className="divide-y divide-white/5">
              {kills.length === 0 ? (
                <div className="p-6"><EmptyState icon="🩸" title="Azeroth holds its breath" sub="No kills recorded yet. Be the first to draw blood." /></div>
              ) : kills.map((kill) => (
                <button
                  key={kill.id}
                  onClick={() => setSelectedKill(kill)}
                  className={`w-full text-left p-4 hover:bg-white/[0.03] transition-colors flex items-center gap-3 ${selectedKill?.id === kill.id ? 'bg-mortal-gold/[0.07] border-l-2 border-mortal-gold' : 'border-l-2 border-transparent'}`}
                >
                  <span className="w-9 h-9 rounded-lg grid place-items-center bg-gradient-to-br from-red-500/20 to-red-900/30 border border-red-500/30 text-sm shrink-0">⚔</span>
                  <span className="flex-1 min-w-0">
                    <span className="flex flex-wrap items-center gap-x-2 gap-y-0.5 text-sm">
                      <span className="text-red-300 font-semibold">{kill.killer_name}</span>
                      {kill.killer_guild && <span className="text-mortal-faint text-xs">&lt;{kill.killer_guild}&gt;</span>}
                      {kill.is_zerg && <span className="text-[10px] font-bold bg-red-600 text-white px-1.5 py-0.5 rounded">ZERG</span>}
                      <span className="text-mortal-faint">→</span>
                      <span className="text-blue-300 font-semibold">{kill.victim_name}</span>
                      {kill.victim_guild && <span className="text-mortal-faint text-xs">&lt;{kill.victim_guild}&gt;</span>}
                    </span>
                    <span className="block text-xs text-mortal-faint mt-0.5 truncate">{kill.zone_name || `Zone ${kill.zone_id}`} · {new Date(kill.kill_time).toLocaleString()}</span>
                  </span>
                  <span className="text-right shrink-0">
                    <span className="block text-mortal-gold font-semibold text-sm">{formatGold(kill.loot_value)}</span>
                    {kill.notoriety > 0 && <span className="block text-[11px] text-red-400">+{kill.notoriety} notoriety</span>}
                  </span>
                </button>
              ))}
            </div>
          </Card>
        </div>

        <div className="lg:col-span-1">
          <Card className="p-5 lg:sticky lg:top-24">
            <div className="mw-eyebrow mb-1">Kill Details</div>
            <h2 className="mw-panel-title mb-4">Anatomy of a fall</h2>
            {selectedKill ? (
              <div className="space-y-3 text-sm animate-fade-up" key={selectedKill.id}>
                {[
                  { l: 'Killer', v: <span className="text-red-300 font-semibold">{selectedKill.killer_name} {selectedKill.killer_guild && <span className="text-mortal-faint font-normal">&lt;{selectedKill.killer_guild}&gt;</span>}</span> },
                  { l: 'Victim', v: <span className="text-blue-300 font-semibold">{selectedKill.victim_name} {selectedKill.victim_guild && <span className="text-mortal-faint font-normal">&lt;{selectedKill.victim_guild}&gt;</span>}</span> },
                  { l: 'Location', v: selectedKill.zone_name || `Zone ${selectedKill.zone_id}` },
                  { l: 'Loot', v: <span className="text-mortal-gold font-semibold">{formatGold(selectedKill.loot_value)}</span> },
                  { l: 'Time', v: new Date(selectedKill.kill_time).toLocaleString() },
                ].map((r) => (
                  <div key={r.l} className="flex justify-between gap-3 py-2 border-b border-white/5 last:border-0">
                    <span className="text-mortal-muted text-xs uppercase tracking-wider font-bold">{r.l}</span>
                    <span className="text-right">{r.v}</span>
                  </div>
                ))}
                {selectedKill.notoriety > 0 && (
                  <div className="rounded-lg bg-red-500/10 border border-red-500/30 px-3 py-2 text-xs text-red-300">☠ +{selectedKill.notoriety} notoriety earned</div>
                )}
              </div>
            ) : (
              <p className="text-sm text-mortal-faint">Select a kill to inspect the bounty, loot and infamy.</p>
            )}
          </Card>
        </div>
      </div>
    </div>
  )
}
