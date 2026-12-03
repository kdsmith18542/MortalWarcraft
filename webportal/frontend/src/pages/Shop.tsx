import { useEffect, useState } from 'react'
import apiClient from '../lib/apiClient'
import { useAuthStore } from '../stores/authStore'
import { PageHeader, Card, LoadingSkeleton, ErrorBox, EmptyState } from '../components/ui'

interface Product {
  id: number; code: string; name: string; description: string; category: string
  price_usd: number; price_credits?: number; is_subscription: boolean; subscription_days?: number
}
interface Subscription { id: number; product_id: number; status: string; started_at: string; expires_at: string; auto_renew: boolean; product?: Product }

const CATEGORY_META: Record<string, { icon: string; blurb: string }> = {
  cosmetic: { icon: '✨', blurb: 'Look like a legend. No power, all glory.' },
  subscription: { icon: '👑', blurb: 'Patron of the war effort.' },
  boost: { icon: '⚡', blurb: 'Skip the grind, never the glory.' },
  currency: { icon: '🪙', blurb: 'Coin for the campaign chest.' },
}

export default function Shop() {
  const [products, setProducts] = useState<Product[]>([])
  const [subscription, setSubscription] = useState<Subscription | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')
  const [selectedCategory, setSelectedCategory] = useState('')
  const [paymentMethod, setPaymentMethod] = useState('stripe')
  const { isAuthenticated } = useAuthStore()

  useEffect(() => {
    fetchProducts()
    if (isAuthenticated) fetchSubscription()
  }, [isAuthenticated])

  const fetchProducts = async () => {
    try {
      const params = selectedCategory ? `?category=${selectedCategory}` : ''
      const res = await apiClient.get(`/shop/products${params}`)
      setProducts(res.data.products || [])
    } catch (err: any) {
      setError(err.response?.data?.error || 'Failed to load products')
    } finally {
      setLoading(false)
    }
  }

  const fetchSubscription = async () => {
    try {
      const res = await apiClient.get('/shop/subscription')
      setSubscription(res.data.subscription)
    } catch { setSubscription(null) }
  }

  const handlePurchase = async (productId: number) => {
    if (!isAuthenticated) { setError('Login to muster the quartermaster.'); return }
    try {
      const res = await apiClient.post('/shop/purchase', { product_id: productId, payment_method: paymentMethod })
      if (res.data.payment_url) window.location.href = res.data.payment_url
      else alert('Purchase created! In production, you would be redirected to payment.')
    } catch (err: any) {
      setError(err.response?.data?.error || 'Purchase failed')
    }
  }

  const handleCancel = async () => {
    if (!confirm('Cancel your patronage? It remains active until expiration.')) return
    try {
      await apiClient.post('/shop/subscription/cancel')
      fetchSubscription()
    } catch (err: any) {
      setError(err.response?.data?.error || 'Failed to cancel')
    }
  }

  const cats = ['all', 'cosmetic', 'subscription', 'boost', 'currency']
  const grouped = products.reduce((acc, p) => {
    (acc[p.category] = acc[p.category] || []).push(p)
    return acc
  }, {} as Record<string, Product[]>)

  if (loading) {
    return (
      <div className="mw-page">
        <PageHeader eyebrow="Quartermaster" title="Shop" sub="Cosmetics and patronage. Never pay-to-win." />
        <LoadingSkeleton rows={4} />
      </div>
    )
  }

  return (
    <div className="mw-page">
      <PageHeader
        eyebrow="Quartermaster"
        title="Shop"
        sub="Cosmetics, patronage and campaign coin. Power is earned in blood, never bought."
      />
      {error && <div className="mb-4"><ErrorBox message={error} /></div>}

      {subscription && (
        <Card className="p-5 mb-5 border-mortal-gold/40">
          <div className="flex flex-wrap items-center gap-4">
            <span className="text-3xl">👑</span>
            <div className="flex-1">
              <div className="font-display font-bold text-white">Active Patronage — {subscription.product?.name}</div>
              <div className="text-xs text-mortal-muted">Expires {new Date(subscription.expires_at).toLocaleDateString()} · {subscription.status}</div>
            </div>
            {subscription.status === 'active' && <button onClick={handleCancel} className="mw-btn-ghost !text-red-300 !border-red-500/30 text-xs">Cancel</button>}
          </div>
        </Card>
      )}

      <div className="flex gap-2 flex-wrap mb-6">
        {cats.map((c) => (
          <button
            key={c}
            onClick={() => { setSelectedCategory(c === 'all' ? '' : c); setTimeout(fetchProducts, 0) }}
            className={`px-4 py-2 rounded-lg text-xs font-bold tracking-wide capitalize border transition-all ${(c === 'all' && !selectedCategory) || selectedCategory === c ? 'text-mortal-gold border-mortal-gold/40 bg-mortal-gold/10' : 'text-mortal-muted border-white/10 bg-white/[0.02] hover:text-white'}`}
          >
            {c}
          </button>
        ))}
        <select value={paymentMethod} onChange={(e) => setPaymentMethod(e.target.value)} className="ml-auto bg-black/40 border border-mortal-line rounded-lg px-3 py-2 text-xs text-white">
          <option value="stripe">Stripe</option>
          <option value="paypal">PayPal</option>
          <option value="credits">Credits</option>
        </select>
      </div>

      {Object.keys(grouped).length === 0 ? (
        <EmptyState icon="🪙" title="Quartermaster is restocking" sub="No wares in this category right now." />
      ) : Object.entries(grouped).map(([cat, list]) => (
        <div key={cat} className="mb-8">
          <div className="flex items-center gap-3 mb-3">
            <span className="text-xl">{CATEGORY_META[cat]?.icon || '📦'}</span>
            <h2 className="font-display text-xl font-bold text-white capitalize">{cat}</h2>
            <span className="text-xs text-mortal-faint">{CATEGORY_META[cat]?.blurb}</span>
          </div>
          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            {list.map((p) => (
              <Card key={p.id} hover className="p-5 flex flex-col">
                <h3 className="font-display font-bold text-white">{p.name}</h3>
                <p className="text-xs text-mortal-muted mt-1 flex-1">{p.description}</p>
                <div className="flex items-end justify-between mt-4 mb-3">
                  <div>
                    <div className="font-display text-2xl font-bold text-gold-gradient">${p.price_usd.toFixed(2)}</div>
                    {p.price_credits && <div className="text-[11px] text-mortal-faint">or {p.price_credits} credits</div>}
                  </div>
                  {p.is_subscription && <span className="mw-chip text-blue-300 border-blue-500/30 bg-blue-500/10">{p.subscription_days}d</span>}
                </div>
                <button onClick={() => handlePurchase(p.id)} className="mw-btn-gold w-full !py-2.5">Purchase</button>
              </Card>
            ))}
          </div>
        </div>
      ))}
    </div>
  )
}
