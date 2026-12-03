import { useEffect, useState } from 'react'
import { Outlet, Link, NavLink, useNavigate, useLocation } from 'react-router-dom'
import { useAuthStore } from '../stores/authStore'

const NAV = [
  { to: '/', label: 'Overview', end: true },
  { to: '/warfronts', label: 'Warfronts' },
  { to: '/killboard', label: 'Killboard' },
  { to: '/map', label: 'Territory Map' },
  { to: '/market', label: 'Market' },
  { to: '/wiki', label: 'Codex' },
  { to: '/shop', label: 'Shop' },
]

function LogoMark() {
  return (
    <span className="relative grid place-items-center w-10 h-10 rounded-xl bg-gradient-to-br from-mortal-goldbright via-mortal-gold to-mortal-golddeep shadow-glow-gold shrink-0">
      <svg viewBox="0 0 24 24" className="w-6 h-6 text-black" fill="currentColor">
        <path d="M12 1.8l2.6 5.6 6 .6-4.5 4 1.3 5.9L12 14.9 6.6 17.9 7.9 12 3.4 8l6-.6L12 1.8z" />
      </svg>
      <span className="absolute -bottom-1 -right-1 w-3.5 h-3.5 rounded-full bg-emerald-500 border-2 border-mortal-darker" title="Realm online" />
    </span>
  )
}

export default function Layout() {
  const { isAuthenticated, logout, user } = useAuthStore()
  const navigate = useNavigate()
  const location = useLocation()
  const [open, setOpen] = useState(false)
  const [clock, setClock] = useState('')

  useEffect(() => {
    const t = setInterval(() => {
      setClock(new Date().toUTCString().slice(17, 25) + ' UTC')
    }, 1000)
    setClock(new Date().toUTCString().slice(17, 25) + ' UTC')
    return () => clearInterval(t)
  }, [])

  useEffect(() => {
    setOpen(false)
  }, [location.pathname])

  const handleLogout = () => {
    logout()
    navigate('/login')
  }

  return (
    <div className="min-h-screen bg-mortal-darker text-gray-200 flex flex-col">
      {/* utility strip */}
      <div className="border-b border-white/5 bg-black/50 backdrop-blur">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 flex items-center justify-between h-9 text-[11px] tracking-wide">
          <div className="flex items-center gap-3 text-mortal-muted">
            <span className="inline-flex items-center gap-1.5">
              <span className="relative flex h-2 w-2">
                <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-emerald-400 opacity-60" />
                <span className="relative inline-flex rounded-full h-2 w-2 bg-emerald-500" />
              </span>
              <span className="font-semibold text-emerald-300">MORTAL · ONLINE</span>
            </span>
            <span className="hidden sm:inline text-mortal-faint">3.3.5a · x1 Hardcore</span>
            <span className="hidden md:inline text-mortal-faint">set realmlist mortalwarcraft.cc</span>
          </div>
          <div className="flex items-center gap-3">
            <span className="text-mortal-faint tabular-nums">{clock}</span>
            <a href="https://mortalwarcraft.cc/" className="text-mortal-gold/80 hover:text-mortal-gold font-semibold">Main site</a>
            <a href="https://discord.gg/mortalwarcraft" rel="noopener" className="text-mortal-gold/80 hover:text-mortal-gold font-semibold">Discord</a>
          </div>
        </div>
      </div>

      {/* main header */}
      <header className="sticky top-0 z-40 border-b border-mortal-gold/15 bg-mortal-darker/85 backdrop-blur-xl">
        <div className="max-w-7xl mx-auto px-4 sm:px-6">
          <div className="flex items-center justify-between h-[68px] gap-4">
            <Link to="/" className="flex items-center gap-3 min-w-0">
              <LogoMark />
              <span className="leading-none">
                <span className="block font-display font-bold text-[17px] tracking-[0.08em] text-white">
                  MORTAL <span className="text-gold-gradient">WARCRAFT</span>
                </span>
                <span className="block text-[10px] tracking-[0.42em] text-mortal-faint font-bold mt-1">MORTAL ATLAS</span>
              </span>
            </Link>

            <nav className="hidden lg:flex items-center gap-1">
              {NAV.map((n) => (
                <NavLink
                  key={n.to}
                  to={n.to}
                  end={n.end}
                  className={({ isActive }) => `mw-navlink ${isActive ? 'mw-navlink-active' : ''}`}
                >
                  {n.label}
                </NavLink>
              ))}
            </nav>

            <div className="hidden lg:flex items-center gap-2">
              {isAuthenticated ? (
                <>
                  <span className="text-xs text-mortal-muted max-w-[140px] truncate">
                    {user?.email || 'Adventurer'}
                  </span>
                  <button onClick={handleLogout} className="mw-btn-ghost !py-2">
                    Logout
                  </button>
                </>
              ) : (
                <>
                  <Link to="/login" className="mw-btn-ghost !py-2">Login</Link>
                  <Link to="/register" className="mw-btn-gold !py-2">Play Free</Link>
                </>
              )}
            </div>

            <button
              className="lg:hidden mw-btn-ghost !px-3 !py-2"
              onClick={() => setOpen(!open)}
              aria-label="Menu"
            >
              {open ? '✕' : '☰'}
            </button>
          </div>
        </div>

        {open && (
          <div className="lg:hidden border-t border-white/5 bg-mortal-dark/95 backdrop-blur-xl">
            <div className="px-4 py-3 grid gap-1">
              {NAV.map((n) => (
                <NavLink
                  key={n.to}
                  to={n.to}
                  end={n.end}
                  className={({ isActive }) =>
                    `px-3 py-2.5 rounded-lg text-sm font-medium ${isActive ? 'text-mortal-gold bg-mortal-gold/10' : 'text-gray-200 hover:bg-white/5'}`
                  }
                >
                  {n.label}
                </NavLink>
              ))}
              <div className="flex gap-2 pt-2">
                {isAuthenticated ? (
                  <button onClick={handleLogout} className="mw-btn-ghost flex-1">Logout</button>
                ) : (
                  <>
                    <Link to="/login" className="mw-btn-ghost flex-1">Login</Link>
                    <Link to="/register" className="mw-btn-gold flex-1">Play Free</Link>
                  </>
                )}
              </div>
            </div>
          </div>
        )}
      </header>

      <main className="flex-1 w-full">
        <Outlet />
      </main>

      <footer className="mt-10 border-t border-mortal-gold/15 bg-black/60">
        <div className="max-w-7xl mx-auto px-4 sm:px-6 py-10 grid grid-cols-2 md:grid-cols-4 gap-8">
          <div className="col-span-2 md:col-span-1">
            <div className="flex items-center gap-2 mb-3">
              <LogoMark />
              <span className="font-display font-bold tracking-wider">MORTAL WARCRAFT</span>
            </div>
            <p className="text-xs text-mortal-muted leading-relaxed max-w-xs">
              A hardcore 3.3.5a overhaul: territory warfare, full-loot red zones,
              stronghold sieges, and a living economy — tracked live by the Atlas.
            </p>
            <div className="mt-3 inline-flex items-center gap-2 text-[11px] text-emerald-300 bg-emerald-500/10 border border-emerald-500/20 rounded-full px-3 py-1">
              <span className="w-1.5 h-1.5 rounded-full bg-emerald-400" /> Realm online
            </div>
          </div>
          <div>
            <div className="mw-eyebrow mb-3">Warfare</div>
            <div className="grid gap-2 text-sm">
              <Link className="text-gray-400 hover:text-mortal-gold" to="/warfronts">Warfronts</Link>
              <Link className="text-gray-400 hover:text-mortal-gold" to="/map">Territory Map</Link>
              <Link className="text-gray-400 hover:text-mortal-gold" to="/killboard">Killboard</Link>
              <Link className="text-gray-400 hover:text-mortal-gold" to="/market">Market</Link>
            </div>
          </div>
          <div>
            <div className="mw-eyebrow mb-3">Compendium</div>
            <div className="grid gap-2 text-sm">
              <Link className="text-gray-400 hover:text-mortal-gold" to="/wiki">Codex</Link>
              <Link className="text-gray-400 hover:text-mortal-gold" to="/wiki/mechanics">Mechanics</Link>
              <Link className="text-gray-400 hover:text-mortal-gold" to="/shop">Shop</Link>
              <Link className="text-gray-400 hover:text-mortal-gold" to="/">Overview</Link>
            </div>
          </div>
          <div>
            <div className="mw-eyebrow mb-3">Connect</div>
            <div className="text-xs text-mortal-muted space-y-2">
              <div className="bg-black/50 border border-mortal-line rounded-lg px-3 py-2 font-mono text-[11px] text-mortal-parchment select-all">
                set realmlist mortalwarcraft.cc
              </div>
              <div>Client 3.3.5a · Patch M-1.1.0</div>
              <div>Survivors co-op relay · UDP 7070</div>
            </div>
          </div>
        </div>
        <div className="border-t border-white/5">
          <div className="max-w-7xl mx-auto px-4 sm:px-6 py-4 flex flex-col sm:flex-row items-center justify-between gap-2 text-[11px] text-mortal-faint">
            <span>© {new Date().getFullYear()} Mortal Warcraft. Clean-room overhaul — not affiliated with Blizzard.</span>
            <span className="tracking-[0.3em] font-display">⚔ MORS · BELLUM · GLORIA ⚔</span>
          </div>
        </div>
      </footer>
    </div>
  )
}
