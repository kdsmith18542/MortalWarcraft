import { Link } from 'react-router-dom'
import { PageHeader, EmptyState } from '../components/ui'

export default function NotFound() {
  return (
    <div className="mw-page">
      <PageHeader eyebrow="Lost" title="Page Not Found" sub="That road leads nowhere." />
      <EmptyState
        icon="🧭"
        title="Nothing stirs here"
        sub="The page you asked for is not in the Atlas."
        action={<Link to="/" className="mw-btn-gold">Back to the Overview</Link>}
      />
    </div>
  )
}
