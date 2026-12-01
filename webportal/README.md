# Mortal Atlas - Web Portal

Web portal for Mortal Warcraft Overhaul ("The Atlas") - Intel tool for sandbox economy and war.

## Tech Stack

- **Frontend:** React + TypeScript + Vite + Tailwind CSS
- **Backend:** Go + Gin + MySQL
- **Mapping:** Leaflet
- **State Management:** Zustand
- **API Client:** Axios + React Query

## Project Structure

```
webportal/
├── backend/          # Go API server
│   ├── main.go
│   ├── go.mod
│   └── internal/
│       ├── api/      # API routes and handlers
│       ├── config/   # Configuration
│       ├── database/ # Database connection
│       ├── models/   # Data models
│       └── services/ # Business logic
└── frontend/         # React application
    ├── src/
    │   ├── components/
    │   ├── pages/
    │   ├── stores/
    │   └── App.tsx
    └── package.json
```

## Setup

### Backend

```bash
cd backend
go mod download
go run main.go
```

Environment variables:
```bash
DB_HOST=localhost
DB_PORT=3306
DB_USER=root
DB_PASS=password
DB_NAME=azerothcore_world
JWT_SECRET=your-secret-key
PORT=8080
FRONTEND_URL=http://localhost:3000
```

### Frontend

```bash
cd frontend
npm ci
npm run dev
```

## Features

### Buildable now
- Backend compiles and passes `go test ./...`.
- JWT register/login/refresh/me routes.
- Dashboard, territory, siege, killboard, market, wiki, character, event, and shop read handlers.
- React routing, layout, dashboard, killboard, map, market, wiki, profile, and shop screens.
- Frontend production build succeeds.
- Frontend container serves the SPA and proxies `/api` to the backend container.

### Not production-ready
- [ ] Real telemetry and database coverage for killboard, market, territory, sieges, and events.
- [ ] Authentication hardening, rate limits, token revocation, and account-to-game linking.
- [ ] Market sales history and verified prices.
- [ ] Admin tooling and authorization.
- [ ] Payment processing and fulfillment. `POST /api/v1/shop/purchase` returns `501` intentionally.
- [ ] Discourse role sync. `POST /api/v1/discourse/sync` returns `501` until it is a signed webhook.
- [ ] Chronicle Realm API and roadmap pages.
- [ ] Deployment, monitoring, backups, and staging verification.

## API Endpoints

See `docs/WEBPORTAL_SPEC_THE_ATLAS.md` for full API specification.

## Development

Backend runs on port 8080, frontend on port 3000. Vite proxies `/api` requests to the backend during development.

```bash
# backend
cd backend
go test ./...
go run .

# frontend
cd frontend
npm ci
npm run build
npm run dev
```

## Status

**Current:** Buildable scaffold, not production-ready. The shop purchase and
Discourse role-sync write paths are disabled until their security and
fulfillment requirements are implemented.

