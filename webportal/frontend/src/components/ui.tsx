import { Link } from 'react-router-dom'
import type { ReactNode } from 'react'

export function PageHeader({
  eyebrow,
  title,
  sub,
  actions,
}: {
  eyebrow?: string
  title: string
  sub?: string
  actions?: ReactNode
}) {
  return (
    <div className="flex flex-wrap items-end justify-between gap-4 mb-6">
      <div>
        {eyebrow && <div className="mw-eyebrow mb-1">{eyebrow}</div>}
        <h1 className="mw-h1 font-display">{title}</h1>
        {sub && <p className="mw-sub max-w-2xl">{sub}</p>}
      </div>
      {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
    </div>
  )
}

export function Card({
  children,
  className = '',
  hover = false,
}: {
  children: ReactNode
  className?: string
  hover?: boolean
}) {
  return (
    <div className={`mw-card ${hover ? 'mw-card-hover' : ''} ${className}`}>{children}</div>
  )
}

export function CardHeader({ title, sub, right }: { title: string; sub?: string; right?: ReactNode }) {
  return (
    <div className="flex items-start justify-between gap-3 px-5 pt-5 pb-4">
      <div>
        <h2 className="mw-panel-title">{title}</h2>
        {sub && <p className="text-xs text-mortal-muted mt-0.5">{sub}</p>}
      </div>
      {right}
    </div>
  )
}

export function LoadingSkeleton({ rows = 3 }: { rows?: number }) {
  return (
    <div className="mw-card p-5 space-y-3 animate-fade-up">
      {Array.from({ length: rows }).map((_, i) => (
        <div key={i} className="mw-skeleton h-12" style={{ opacity: 1 - i * 0.15 }} />
      ))}
      <p className="text-center text-xs text-mortal-faint pt-2 tracking-widest uppercase">Consulting the Atlas…</p>
    </div>
  )
}

export function EmptyState({
  icon,
  title,
  sub,
  action,
}: {
  icon?: string
  title: string
  sub?: string
  action?: ReactNode
}) {
  return (
    <div className="mw-card p-10 text-center">
      {icon && <div className="text-4xl mb-3">{icon}</div>}
      <div className="font-display font-bold text-lg text-white">{title}</div>
      {sub && <p className="text-sm text-mortal-muted mt-1 max-w-md mx-auto">{sub}</p>}
      {action && <div className="mt-4 flex justify-center">{action}</div>}
    </div>
  )
}

export function ErrorBox({ message, retry }: { message: string; retry?: () => void }) {
  return (
    <div className="rounded-xl border border-red-500/40 bg-red-950/40 p-4 flex items-start gap-3">
      <span className="text-red-400 text-xl leading-none">⚠</span>
      <div className="flex-1">
        <div className="text-red-300 text-sm font-semibold">Something stirred in the dark</div>
        <div className="text-red-200/70 text-sm">{message}</div>
      </div>
      {retry && (
        <button onClick={retry} className="mw-btn-ghost !px-3 !py-1.5 text-xs shrink-0">
          Retry
        </button>
      )}
    </div>
  )
}

export function FactionBar({ horde, alliance, independent }: { horde: number; alliance: number; independent: number }) {
  const total = horde + alliance + independent
  if (total <= 0) {
    return (
      <div>
        <div className="flex h-2.5 rounded-full overflow-hidden bg-black/50 border border-white/10">
          <div className="bg-gradient-to-r from-red-600/70 to-red-400/70" style={{ width: '38%' }} />
          <div className="bg-gradient-to-r from-blue-600/70 to-blue-400/70" style={{ width: '34%' }} />
          <div className="bg-gradient-to-r from-gray-500/70 to-gray-400/70 flex-1" />
        </div>
        <div className="flex justify-between mt-2 text-xs">
          <span className="text-red-400 font-semibold">● Horde —</span>
          <span className="text-blue-400 font-semibold">● Alliance —</span>
          <span className="text-gray-400 font-semibold">● Awaiting war-reports</span>
        </div>
      </div>
    )
  }
  const hp = Math.round((horde / total) * 100)
  const ap = Math.round((alliance / total) * 100)
  return (
    <div>
      <div className="flex h-2.5 rounded-full overflow-hidden bg-black/50 border border-white/10">
        <div className="bg-gradient-to-r from-red-600 to-red-400 transition-all" style={{ width: `${hp}%` }} />
        <div className="bg-gradient-to-r from-blue-600 to-blue-400 transition-all" style={{ width: `${ap}%` }} />
        <div className="bg-gradient-to-r from-gray-500 to-gray-400 transition-all flex-1" />
      </div>
      <div className="flex justify-between mt-2 text-xs">
        <span className="text-red-400 font-semibold">● Horde {hp}%</span>
        <span className="text-blue-400 font-semibold">● Alliance {ap}%</span>
        <span className="text-gray-400 font-semibold">● Free {100 - hp - ap}%</span>
      </div>
    </div>
  )
}

export function StatTile({
  label,
  value,
  sub,
  accent = 'gold',
}: {
  label: string
  value: string
  sub?: string
  accent?: 'gold' | 'red' | 'blue' | 'green'
}) {
  const colors: Record<string, string> = {
    gold: 'text-gold-gradient',
    red: 'text-red-400',
    blue: 'text-blue-400',
    green: 'text-emerald-400',
  }
  return (
    <div className="mw-card mw-card-hover p-5">
      <div className="text-[11px] uppercase tracking-[0.18em] text-mortal-faint font-bold">{label}</div>
      <div className={`font-display text-3xl font-bold mt-1 ${colors[accent]}`}>{value}</div>
      {sub && <div className="text-xs text-mortal-muted mt-1">{sub}</div>}
    </div>
  )
}

export function GoldLinkButton({ to, children }: { to: string; children: ReactNode }) {
  return (
    <Link to={to} className="mw-btn-gold">
      {children}
    </Link>
  )
}

export function GhostLinkButton({ to, children }: { to: string; children: ReactNode }) {
  return (
    <Link to={to} className="mw-btn-ghost">
      {children}
    </Link>
  )
}

export function LiveDot({ live, label }: { live: boolean; label: string }) {
  return (
    <span className={`mw-chip ${live ? 'text-emerald-300 border-emerald-500/40 bg-emerald-500/10' : 'text-gray-300 border-white/15 bg-white/5'}`}>
      <span className="relative flex h-2 w-2">
        {live && <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-emerald-400 opacity-75" />}
        <span className={`relative inline-flex rounded-full h-2 w-2 ${live ? 'bg-emerald-500' : 'bg-gray-500'}`} />
      </span>
      {label}
    </span>
  )
}
