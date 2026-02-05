# 🎨 RTC Frontend - Documentation

## 🚀 Stack Technique

- **Framework**: Next.js 15 (App Router)
- **Language**: TypeScript
- **Styling**: Tailwind CSS + Custom CSS
- **State Management**: React Hooks (useState, useEffect)
- **HTTP Client**: Fetch API (custom wrapper)
- **WebSocket**: Native WebSocket API

---

## 📁 Structure du Projet

client/
├── src/
│   ├── app/                    # Pages Next.js (App Router)
│   │   ├── page.tsx           # Home page
│   │   ├── login/             # Login/Register page
│   │   ├── servers/           # Servers list page
│   │   └── chat/[id]/         # Chat page (dynamic route)
│   ├── components/            # Composants React réutilisables
│   ├── lib/                   # Utilities & API
│   │   ├── api.ts            # API client (fetch)
│   │   ├── websocket.ts      # WebSocket client
│   │   ├── auth.ts           # Auth helpers
│   │   ├── types.ts          # TypeScript types
│   │   ├── errors.ts         # Error handling
│   │   └── mock.ts           # Mock data (dev only)
│   └── styles/
│       └── globals.css       # Global styles + theme
├── public/                    # Static assets
└── package.json