import { useState } from 'react'
import { Link, useNavigate } from 'react-router-dom'
import apiClient from '../lib/apiClient'
import { useAuthStore } from '../stores/authStore'

function AuthShell({ title, sub, children, flip }: { title: string; sub: string; children: React.ReactNode; flip: { t: string; to: string; l: string } }) {
  return (
    <div className="mw-page !max-w-none !p-0">
      <div className="grid lg:grid-cols-2 min-h-[calc(100vh-160px)]">
        {/* art panel */}
        <div className="relative hidden lg:flex flex-col justify-center overflow-hidden p-10">
          <div className="absolute inset-0 bg-gradient-to-br from-[#1a1210] via-[#101018] to-black" />
          <div className="absolute inset-0 opacity-20" style={{ backgroundImage: 'linear-gradient(rgba(232,182,76,0.15) 1px, transparent 1px), linear-gradient(90deg, rgba(232,182,76,0.15) 1px, transparent 1px)', backgroundSize: '36px 36px', maskImage: 'radial-gradient(ellipse 80% 70% at 50% 40%, black, transparent 75%)' }} />
          <div className="absolute inset-0 bg-hero-radial" />
          <div className="relative">
            <div className="mw-eyebrow mb-2">Mortal Warcraft · 3.3.5a Hardcore</div>
            <div className="font-display text-4xl font-bold leading-tight text-white">EVERY KEEP FALLS.<br /><span className="text-gold-gradient">LEGENDS HOLD.</span></div>
            <p className="text-sm text-gray-400 mt-3 max-w-md">Full-loot sieges, guild empires, midnight horde incursions — one Atlas to record it all.</p>
            <div className="mt-5 flex gap-2 text-[11px]">
              {['⚔ Full-loot PvP', '🏰 Sieges', '⚖ Living market'].map((t) => (
                <span key={t} className="px-3 py-1.5 rounded-full border border-white/10 bg-white/5 text-gray-300">{t}</span>
              ))}
            </div>
          </div>
        </div>
        {/* form panel */}
        <div className="flex items-center justify-center p-6 sm:p-10">
          <div className="w-full max-w-md">
            <div className="mw-card p-7 sm:p-8">
              <div className="mw-eyebrow">Mortal Atlas</div>
              <h1 className="font-display text-2xl font-bold text-white mt-1">{title}</h1>
              <p className="text-sm text-mortal-muted mt-1 mb-6">{sub}</p>
              {children}
              <div className="mt-5 text-center text-sm text-mortal-muted">
                {flip.t} <Link to={flip.to} className="text-mortal-gold hover:underline font-semibold">{flip.l}</Link>
              </div>
            </div>
            <p className="text-center text-[11px] text-mortal-faint mt-4">set realmlist mortalwarcraft.cc · 3.3.5a · Patch M</p>
          </div>
        </div>
      </div>
    </div>
  )
}

export function LoginPage() {
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(false)
  const navigate = useNavigate()
  const { login } = useAuthStore()

  const submit = async (e: React.FormEvent) => {
    e.preventDefault()
    setError(''); setLoading(true)
    try {
      const res = await apiClient.post('/auth/login', { email, password })
      login(res.data.token, res.data.user)
      navigate('/')
    } catch (err: any) {
      setError(err.response?.data?.error || 'Login failed')
    } finally { setLoading(false) }
  }

  return (
    <AuthShell title="Welcome back, champion" sub="The war waited for you." flip={{ t: "Don't have an account?", to: '/register', l: 'Enlist free' }}>
      {error && <div className="rounded-lg bg-red-600/15 border border-red-500/40 text-red-300 text-sm px-4 py-2.5 mb-4">{error}</div>}
      <form onSubmit={submit} className="space-y-4">
        <div><label className="mw-label" htmlFor="email">Email</label><input id="email" type="email" value={email} onChange={(e) => setEmail(e.target.value)} required className="mw-input" placeholder="you@azeroth.gg" /></div>
        <div><label className="mw-label" htmlFor="password">Password</label><input id="password" type="password" value={password} onChange={(e) => setPassword(e.target.value)} required className="mw-input" placeholder="••••••••" /></div>
        <button type="submit" disabled={loading} className="mw-btn-gold w-full !py-3">{loading ? 'Marching…' : 'Enter the Atlas'}</button>
      </form>
    </AuthShell>
  )
}

export function RegisterPage() {
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [confirm, setConfirm] = useState('')
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(false)
  const navigate = useNavigate()
  const { login } = useAuthStore()

  const submit = async (e: React.FormEvent) => {
    e.preventDefault()
    setError('')
    if (password !== confirm) { setError('Passwords do not match'); return }
    if (password.length < 8) { setError('Password must be at least 8 characters'); return }
    setLoading(true)
    try {
      const res = await apiClient.post('/auth/register', { email, password })
      login(res.data.token, res.data.user)
      navigate('/')
    } catch (err: any) {
      setError(err.response?.data?.error || 'Registration failed')
    } finally { setLoading(false) }
  }

  return (
    <AuthShell title="Enlist for war" sub="Free forever. Glory costs blood." flip={{ t: 'Already enlisted?', to: '/login', l: 'Login' }}>
      {error && <div className="rounded-lg bg-red-600/15 border border-red-500/40 text-red-300 text-sm px-4 py-2.5 mb-4">{error}</div>}
      <form onSubmit={submit} className="space-y-4">
        <div><label className="mw-label" htmlFor="email">Email</label><input id="email" type="email" value={email} onChange={(e) => setEmail(e.target.value)} required className="mw-input" placeholder="you@azeroth.gg" /></div>
        <div><label className="mw-label" htmlFor="password">Password</label><input id="password" type="password" value={password} onChange={(e) => setPassword(e.target.value)} required minLength={8} className="mw-input" placeholder="Min. 8 characters" /></div>
        <div><label className="mw-label" htmlFor="confirm">Confirm password</label><input id="confirm" type="password" value={confirm} onChange={(e) => setConfirm(e.target.value)} required className="mw-input" placeholder="Repeat it" /></div>
        <button type="submit" disabled={loading} className="mw-btn-gold w-full !py-3">{loading ? 'Enlisting…' : 'Claim your banner'}</button>
      </form>
    </AuthShell>
  )
}
