import { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import apiClient from '../lib/apiClient'
import { PageHeader, Card, LoadingSkeleton, EmptyState } from '../components/ui'

interface MarketItem {
  item_entry: number
  item_name: string
  seller_name: string
  location: string
  zone_id: number
  price: number
  stock: number
  is_red_zone: boolean
}

interface ArbitrageOpportunity {
  item_entry: number
  item_name: string
  buy_location: string
  buy_price: number
  sell_location: string
  sell_price: number
  profit: number
  risk_level: string
}

export default function Market() {
  const [items, setItems] = useState<MarketItem[]>([])
  const [arbitrage, setArbitrage] = useState<ArbitrageOpportunity[]>([])
  const [loading, setLoading] = useState(true)
  const [searchQuery, setSearchQuery] = useState('')
  const [activeTab, setActiveTab] = useState<'items' | 'arbitrage'>('items')

  useEffect(() => {
    if (activeTab === 'items') fetchItems()
    else fetchArbitrage()
  }, [activeTab])

  const fetchItems = async () => {
    setLoading(true)
    try {
      const params = new URLSearchParams()
      if (searchQuery) params.append('q', searchQuery)
      const res = await apiClient.get(`/market/search?${params}`)
      setItems(res.data.items || [])
    } catch { setItems([]) } finally { setLoading(false) }
  }

  const fetchArbitrage = async () => {
    setLoading(true)
    try {
      const res = await apiClient.get('/market/arbitrage')
      setArbitrage(res.data.opportunities || [])
    } catch { setArbitrage([]) } finally { setLoading(false) }
  }

  const formatGold = (copper: number) => `${Math.floor(copper / 10000)}g ${Math.floor((copper % 10000) / 100)}s ${copper % 100}c`

  return (
    <div className="mw-page">
      <PageHeader eyebrow="Economy" title="Market Tracker" sub="Every stall, every price, every margin — across safe roads and red zones." />

      <div className="mw-card p-1.5 flex gap-1 mb-4 w-fit">
        {(['items', 'arbitrage'] as const).map((t) => (
          <button
            key={t}
            onClick={() => setActiveTab(t)}
            className={`px-4 py-2 rounded-lg text-sm font-semibold transition-all ${activeTab === t ? 'bg-mortal-gold/15 text-mortal-gold border border-mortal-gold/30' : 'text-mortal-muted hover:text-white'}`}
          >
            {t === 'items' ? '⚖ Market Items' : '📈 Arbitrage'}
          </button>
        ))}
      </div>

      {activeTab === 'items' && (
        <form onSubmit={(e) => { e.preventDefault(); fetchItems() }} className="flex gap-2 mb-4">
          <input value={searchQuery} onChange={(e) => setSearchQuery(e.target.value)} placeholder="Search items or sellers…" className="mw-input" />
          <button type="submit" className="mw-btn-gold shrink-0">Search</button>
        </form>
      )}

      {loading ? <LoadingSkeleton rows={6} /> : activeTab === 'items' ? (
        <Card>
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-white/5 text-left">
                  {['Item', 'Seller', 'Location', 'Price', 'Stock', 'Zone'].map((h, i) => (
                    <th key={h} className={`px-4 py-3 mw-table-head ${i >= 3 ? 'text-right' : ''} ${h === 'Zone' ? '!text-center' : ''}`}>{h}</th>
                  ))}
                </tr>
              </thead>
              <tbody className="divide-y divide-white/5">
                {items.length === 0 ? (
                  <tr><td colSpan={6} className="p-6"><EmptyState icon="⚖️" title="No wares on the scales" sub="Try a different search — or be the first to list." /></td></tr>
                ) : items.map((item, idx) => (
                  <tr key={idx} className="hover:bg-mortal-gold/[0.04] transition-colors">
                    <td className="px-4 py-2.5 font-semibold text-white">{item.item_name}</td>
                    <td className="px-4 py-2.5"><Link to={`/character/${item.seller_name}`} className="text-mortal-gold hover:underline">{item.seller_name}</Link></td>
                    <td className="px-4 py-2.5 text-mortal-muted">{item.location}</td>
                    <td className="px-4 py-2.5 text-right text-mortal-gold font-semibold whitespace-nowrap">{formatGold(item.price)}</td>
                    <td className="px-4 py-2.5 text-right tabular-nums">{item.stock}</td>
                    <td className="px-4 py-2.5 text-center">
                      {item.is_red_zone
                        ? <span className="mw-chip text-red-300 border-red-500/40 bg-red-500/10">RED</span>
                        : <span className="mw-chip text-emerald-300 border-emerald-500/40 bg-emerald-500/10">SAFE</span>}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Card>
      ) : (
        <Card>
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-white/5 text-left">
                  {['Item', 'Buy', 'Sell', 'Profit', 'Risk'].map((h) => (
                    <th key={h} className="px-4 py-3 mw-table-head">{h}</th>
                  ))}
                </tr>
              </thead>
              <tbody className="divide-y divide-white/5">
                {arbitrage.length === 0 ? (
                  <tr><td colSpan={5} className="p-6"><EmptyState icon="📈" title="No margins today" sub="The market is efficient — for now. Check back after the next siege." /></td></tr>
                ) : arbitrage.map((o, idx) => (
                  <tr key={idx} className="hover:bg-mortal-gold/[0.04]">
                    <td className="px-4 py-2.5 font-semibold text-white">{o.item_name}</td>
                    <td className="px-4 py-2.5 text-mortal-muted">{o.buy_location} · <span className="text-white">{formatGold(o.buy_price)}</span></td>
                    <td className="px-4 py-2.5 text-mortal-muted">{o.sell_location} · <span className="text-white">{formatGold(o.sell_price)}</span></td>
                    <td className="px-4 py-2.5 text-emerald-400 font-bold">+{formatGold(o.profit)}</td>
                    <td className="px-4 py-2.5">
                      <span className={`mw-chip ${o.risk_level === 'high' ? 'text-red-300 border-red-500/40 bg-red-500/10' : o.risk_level === 'medium' ? 'text-amber-300 border-amber-500/40 bg-amber-500/10' : 'text-emerald-300 border-emerald-500/40 bg-emerald-500/10'}`}>
                        {o.risk_level.toUpperCase()}
                      </span>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Card>
      )}
    </div>
  )
}
