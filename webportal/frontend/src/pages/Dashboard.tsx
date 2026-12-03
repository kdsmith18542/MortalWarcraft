import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import apiClient from '../lib/apiClient'
import { FactionBar, LiveDot } from '../components/ui'

interface GlobalStatus {
  territory_control: { horde: number; alliance: number; independent: number; total: number }
  active_bosses: any[]
  midnight_horde: { is_active: boolean; next_event: string }
  online?: number
  sieges_upcoming?: number
}

const FEATURES = [
  { icon: '⚔️', title: 'Full-Loot Warfare', text: 'Red zones, sieges and midnight horde events where every kill writes history — and drops loot.' },
  { icon: '🏰', title: 'Strongholds', text: 'Guilds tax, fortify and lose territory on a living map. Hold the keep or raze it.' },
  { icon: '📜', title: 'Hardcore x1', text: 'Slow-burn 3.3.5a progression with mastery, survival mechanics and real risk.' },
  { icon: '⚖️', title: 'Player Economy', text: 'Arbitrage, bounties and market tracking across every zone and vendor.' },
]

const STEPS = [
  { n: '01', t: 'Create account', d: 'Register in 20 seconds. No pay-to-win — just war.' },
  { n: '02', t: 'Set realmlist', d: '3.3.5a client → set realmlist mortalwarcraft.cc' },
  { n: '03', t: 'Install patch M', d: 'Launcher auto-patches. Patch M-1.1.0 required.' },
  { n: '04', t: 'Enter Azeroth', d: 'Pick your banner. The Atlas records everything.' },
]

export default function Dashboard() {
  const [status, setStatus] = useState<GlobalStatus | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    fetchStatus()
    // Safety: never leave skeletons hanging if the API hangs.
    const guard = setTimeout(() => setLoading(false), 8000)
    const interval = setInterval(fetchStatus, 5 * 60 * 1000)
    return () => {
      clearTimeout(guard)
      clearInterval(interval)
    }
  }, [])

  const fetchStatus = async () => {
    try {
      const res = await apiClient.get('/dashboard')
      setStatus(res.data)
      setError(null)
    } catch (err: any) {
      setError(err.response?.data?.error || 'Atlas link severed — showing cached war-tales')
    } finally {
      setLoading(false)
    }
  }

  const tc = status?.territory_control || { horde: 0, alliance: 0, independent: 0, total: 0 }
  const total = tc.total || 1

  return (
    <div>
      {/* HERO */}
      <section className="relative overflow-hidden">
        <div className="absolute inset-0 bg-hero-radial" />
        <div
          className="absolute inset-0 opacity-[0.16]"
          style={{
            backgroundImage:
              'linear-gradient(rgba(232,182,76,0.12) 1px, transparent 1px), linear-gradient(90deg, rgba(232,182,76,0.12) 1px, transparent 1px)',
            backgroundSize: '44px 44px',
            maskImage: 'radial-gradient(ellipse 75% 80% at 50% 20%, black 30%, transparent 75%)',
          }}
        />
        <div className="absolute inset-x-0 bottom-0 h-28 bg-gradient-to-t from-mortal-darker to-transparent" />

        <div className="relative max-w-7xl mx-auto px-4 sm:px-6 pt-12 sm:pt-16 pb-8 text-center">
          <div className="inline-flex items-center gap-2 text-[11px] font-bold tracking-[0.25em] text-mortal-gold bg-mortal-gold/10 border border-mortal-gold/25 rounded-full px-4 py-1.5 mb-5">
            <span className="w-1.5 h-1.5 rounded-full bg-mortal-gold animate-pulse" />
            SEASON OF CONQUEST · 3.3.5a HARDCORE
          </div>
          <h1 className="font-display font-bold text-4xl sm:text-6xl leading-[1.05] tracking-tight">
            <span className="text-white">CONQUER AZEROTH.</span>
            <br />
            <span className="text-gold-gradient">HOLD IT OR LOSE IT.</span>
          </h1>
          <p className="mt-4 text-sm sm:text-base text-gray-400 max-w-2xl mx-auto leading-relaxed">
            Territory warfare, full-loot sieges, guild politics and a living economy —
            tracked live by the Mortal Atlas. Every stronghold, bounty and betrayal, etched in gold.
          </p>
          <div className="mt-6 flex flex-wrap justify-center gap-3">
            <Link to="/register" className="mw-btn-gold !px-7 !py-3 !text-sm">
              Begin Your Conquest
            </Link>
            <Link to="/map" className="mw-btn-ghost !px-7 !py-3 !text-sm">
              View Live War Map →
            </Link>
          </div>

          {/* stat strip */}
          <div className="mt-8 grid grid-cols-2 lg:grid-cols-4 gap-3 max-w-4xl mx-auto text-left">
            {[
              { l: 'Strongholds', v: tc.total ? String(tc.total) : '—', s: 'contested keeps' },
              { l: 'Midnight Horde', v: status?.midnight_horde?.is_active ? 'ACTIVE' : 'Dormant', s: status?.midnight_horde?.is_active && status.midnight_horde.next_event ? `ends ${new Date(status.midnight_horde.next_event).toLocaleTimeString()}` : 'no incursion in progress' },
              { l: 'World Bosses', v: String(status?.active_bosses?.length || 0), s: 'active right now' },
              { l: 'Atlas Link', v: error ? 'Cached' : 'Live', s: error || 'refreshes every 5 min' },
            ].map((s) => (
              <div key={s.l} className="mw-card px-4 py-3.5">
                <div className="text-[10px] uppercase tracking-[0.2em] text-mortal-faint font-bold">{s.l}</div>
                <div className="font-display text-xl font-bold text-white mt-0.5 truncate">{s.v}</div>
                <div className="text-[11px] text-mortal-muted truncate">{s.s}</div>
              </div>
            ))}
          </div>
        </div>
      </section>

      <div className="max-w-7xl mx-auto px-4 sm:px-6 pb-10 space-y-6">
        {/* REALM + TERRITORY */}
        <section className="grid grid-cols-1 lg:grid-cols-3 gap-4">
          {/* realm card — warmane style */}
          <div className="mw-card overflow-hidden">
            <div className="h-1.5 bg-gradient-to-r from-mortal-goldbright via-mortal-gold to-mortal-golddeep" />
            <div className="p-5">
              <div className="flex items-center justify-between mb-1">
                <div className="mw-eyebrow">Realm</div>
                <LiveDot live={!error} label={error ? 'CACHED' : 'ONLINE'} />
              </div>
              <h2 className="font-display text-2xl font-bold text-white">MORTAL</h2>
              <p className="text-xs text-mortal-muted">3.3.5a · x1 · Hardcore · Full-loot red zones</p>
              <div className="mt-4 space-y-2.5 text-sm">
                {[
                  { k: 'Strongholds claimed', v: `${(tc.horde || 0) + (tc.alliance || 0)} / ${tc.total || 0}`, bar: tc.total ? Math.round((((tc.horde || 0) + (tc.alliance || 0)) / tc.total) * 100) : 0, c: 'from-mortal-gold to-mortal-goldbright' },
                  { k: 'Free keeps', v: `${tc.independent || 0}`, bar: tc.total ? Math.round(((tc.independent || 0) / tc.total) * 100) : 0, c: 'from-emerald-500 to-emerald-300' },
                ].map((r) => (
                  <div key={r.k}>
                    <div className="flex justify-between text-xs mb-1">
                      <span className="text-mortal-muted">{r.k}</span>
                      <span className="font-semibold text-white">{r.v}</span>
                    </div>
                    <div className="h-1.5 rounded-full bg-black/60 border border-white/10 overflow-hidden">
                      <div className={`h-full rounded-full bg-gradient-to-r ${r.c}`} style={{ width: `${r.bar}%` }} />
                    </div>
                  </div>
                ))}
              </div>
              <div className="mt-4 grid grid-cols-2 gap-2">
                <Link to="/register" className="mw-btn-gold !py-2 text-center">Play Now</Link>
                <Link to="/wiki" className="mw-btn-ghost !py-2 text-center">How to Join</Link>
              </div>
              <div className="mt-3 font-mono text-[11px] text-mortal-faint bg-black/50 border border-mortal-line rounded-lg px-3 py-2 select-all">
                set realmlist mortalwarcraft.cc
              </div>
            </div>
          </div>

          {/* territory */}
          <div className="mw-card p-5 lg:col-span-2">
            <div className="flex items-center justify-between mb-4">
              <div>
                <div className="mw-eyebrow">Live War</div>
                <h2 className="mw-panel-title text-xl">Territory Control</h2>
              </div>
              <Link to="/map" className="text-xs font-semibold text-mortal-gold hover:underline">Open map →</Link>
            </div>
            {loading ? (
              <div className="space-y-3">
                <div className="mw-skeleton h-8" /><div className="mw-skeleton h-8" /><div className="mw-skeleton h-8" />
              </div>
            ) : (
              <>
                <FactionBar horde={tc.horde} alliance={tc.alliance} independent={tc.independent} />
                <div className="grid grid-cols-3 gap-3 mt-4">
                  {[
                    { n: 'Horde', c: tc.horde, cls: 'text-red-400', pct: Math.round((tc.horde / total) * 100) },
                    { n: 'Alliance', c: tc.alliance, cls: 'text-blue-400', pct: Math.round((tc.alliance / total) * 100) },
                    { n: 'Free', c: tc.independent, cls: 'text-gray-300', pct: Math.round((tc.independent / total) * 100) },
                  ].map((f) => (
                    <div key={f.n} className="rounded-lg bg-black/40 border border-white/5 p-3 text-center">
                      <div className={`font-display text-2xl font-bold ${f.cls}`}>{f.c}</div>
                      <div className="text-[11px] text-mortal-muted">{f.n} · {f.pct}%</div>
                    </div>
                  ))}
                </div>
              </>
            )}
            <div className="ornate-divider my-4"><span className="font-display text-[11px] tracking-[0.3em] text-mortal-gold">◆</span></div>
            <div className="grid sm:grid-cols-2 gap-3">
              <div className="rounded-lg border border-mortal-line bg-black/30 p-4">
                <div className="text-xs font-bold uppercase tracking-wider text-mortal-muted mb-2">Active World Bosses</div>
                {status?.active_bosses?.length ? (
                  <div className="space-y-1.5 max-h-28 overflow-auto">
                    {status.active_bosses.slice(0, 5).map((b: any, i: number) => (
                      <div key={i} className="text-sm text-mortal-gold">☠ {b.boss_name} <span className="text-mortal-faint">· {b.zone_name}</span></div>
                    ))}
                  </div>
                ) : (
                  <div className="text-sm text-mortal-faint">No bosses prowl right now.</div>
                )}
              </div>
              <div className="rounded-lg border border-mortal-line bg-black/30 p-4">
                <div className="text-xs font-bold uppercase tracking-wider text-mortal-muted mb-2">Midnight Horde</div>
                <div className={`font-display font-bold ${status?.midnight_horde?.is_active ? 'text-red-400' : 'text-gray-300'}`}>
                  {status?.midnight_horde?.is_active ? '⚔ INCURSION ACTIVE' : '○ Dormant'}
                </div>
                <div className="text-xs text-mortal-muted mt-1">
                  {status?.midnight_horde?.is_active && status.midnight_horde.next_event ? `Ends: ${new Date(status.midnight_horde.next_event).toLocaleString()}` : 'Scouts watch the treeline…'}
                </div>
              </div>
            </div>
          </div>
        </section>

        {/* FEATURES */}
        <section>
          <div className="flex items-end justify-between mb-3">
            <div>
              <div className="mw-eyebrow">Why Mortal</div>
              <h2 className="font-display text-xl font-bold text-white">Built for the bold</h2>
            </div>
            <Link to="/wiki" className="text-xs text-mortal-gold hover:underline font-semibold">Read the Codex →</Link>
          </div>
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
            {FEATURES.map((f) => (
              <div key={f.title} className="mw-card mw-card-hover p-5">
                <div className="text-2xl mb-2">{f.icon}</div>
                <div className="font-display font-bold text-white">{f.title}</div>
                <p className="text-xs text-mortal-muted mt-1.5 leading-relaxed">{f.text}</p>
              </div>
            ))}
          </div>
        </section>

        {/* HOW TO PLAY + QUICK LINKS */}
        <section className="grid grid-cols-1 lg:grid-cols-5 gap-4">
          <div className="mw-card p-5 lg:col-span-3">
            <div className="mw-eyebrow">Deployment</div>
            <h2 className="mw-panel-title text-xl mb-4">Enter Azeroth in four marches</h2>
            <div className="grid sm:grid-cols-2 gap-3">
              {STEPS.map((s) => (
                <div key={s.n} className="rounded-lg border border-white/5 bg-black/30 p-4 hover:border-mortal-gold/40 transition-colors">
                  <div className="font-display text-mortal-gold/60 font-bold text-sm">{s.n}</div>
                  <div className="font-semibold text-white text-sm mt-0.5">{s.t}</div>
                  <div className="text-xs text-mortal-muted mt-1">{s.d}</div>
                </div>
              ))}
            </div>
          </div>
          <div className="lg:col-span-2 grid gap-3">
            {[
              { to: '/killboard', t: 'Recent Kills', d: 'Who bled, where, and for how much loot.', icon: '🩸' },
              { to: '/warfronts', t: 'Warfronts & Sieges', d: 'Sign up, lock in, and storm the keep.', icon: '🏰' },
              { to: '/market', t: 'Market Tracker', d: 'Arbitrage across every stall in Azeroth.', icon: '⚖️' },
            ].map((q) => (
              <Link key={q.to} to={q.to} className="mw-card mw-card-hover p-4 flex items-center gap-4">
                <span className="text-2xl">{q.icon}</span>
                <span>
                  <span className="block font-display font-bold text-white">{q.t}</span>
                  <span className="block text-xs text-mortal-muted">{q.d}</span>
                </span>
                <span className="ml-auto text-mortal-gold">→</span>
              </Link>
            ))}
          </div>
        </section>
      </div>
    </div>
  )
}
