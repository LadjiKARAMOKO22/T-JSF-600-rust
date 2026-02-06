# RTC - Real Time Chat

Application de Chat en Temps Réel — clone Discord.

## Stack technique

- **Backend** : Rust + Axum
- **Frontend** : Next.js + React + Tailwind CSS
- **Base de données** : PostgreSQL (users, servers, channels) + MongoDB (messages)
- **Temps réel** : WebSocket natif (Axum)

## Équipe

| Membre | Rôle | Responsabilité |
|--------|------|----------------|
| Zakary | Database & Auth | PostgreSQL, Argon2, JWT, middleware |
| Lucas | API Core | CRUD endpoints, permissions, tests |
| Ladji | WebSocket & Messages | WS broadcast, MongoDB persistence |
| Noémi | Frontend | Next.js App Router, composants UI |

## Prérequis

- Rust (≥ 1.75)
- Node.js (≥ 18)
- PostgreSQL (≥ 15)
- MongoDB (≥ 6)

## Installation

### Backend

```bash
cd server
cp .env.example .env
# Éditer .env avec vos paramètres de connexion

# Lancer la base de données
psql -U postgres -c "CREATE DATABASE rtc;"

# Lancer le serveur
cargo run
```

Le serveur démarre sur `http://localhost:3000`.

### Frontend

```bash
cd client
npm install
npm run dev
```

Le client démarre sur `http://localhost:3001`.

## API Endpoints

### Authentification
| Méthode | Endpoint | Description |
|---------|----------|-------------|
| POST | `/auth/signup` | Inscription |
| POST | `/auth/login` | Connexion |
| POST | `/auth/logout` | Déconnexion |
| GET | `/me` | Profil utilisateur courant |

### Serveurs
| Méthode | Endpoint | Description |
|---------|----------|-------------|
| POST | `/servers` | Créer un serveur |
| GET | `/servers` | Lister mes serveurs |
| GET | `/servers/:id` | Détails d'un serveur |
| PUT | `/servers/:id` | Modifier un serveur |
| DELETE | `/servers/:id` | Supprimer un serveur |
| POST | `/servers/:id/join` | Rejoindre un serveur |
| DELETE | `/servers/:id/leave` | Quitter un serveur |
| GET | `/servers/:id/members` | Lister les membres |
| PUT | `/servers/:id/members/:userId` | Changer le rôle |

### Channels
| Méthode | Endpoint | Description |
|---------|----------|-------------|
| POST | `/servers/:id/channels` | Créer un channel |
| GET | `/servers/:id/channels` | Lister les channels |
| GET | `/channels/:id` | Détails |
| PUT | `/channels/:id` | Modifier |
| DELETE | `/channels/:id` | Supprimer |

### Messages
| Méthode | Endpoint | Description |
|---------|----------|-------------|
| POST | `/channels/:id/messages` | Envoyer |
| GET | `/channels/:id/messages` | Historique |
| DELETE | `/messages/:id` | Supprimer |

### WebSocket
| Endpoint | Description |
|----------|-------------|
| `WS /ws?token=JWT` | Connexion temps réel |

Voir [WEBSOCKET.md](./WEBSOCKET.md) pour la spécification complète.

## Rôles et permissions

| Action | Member | Admin | Owner |
|--------|--------|-------|-------|
| Écrire un message | ✅ | ✅ | ✅ |
| Supprimer son message | ✅ | ✅ | ✅ |
| Voir les membres | ✅ | ✅ | ✅ |
| Voir les connectés | ✅ | ✅ | ✅ |
| Créer un channel | ❌ | ✅ | ✅ |
| Modifier un channel | ❌ | ✅ | ✅ |
| Supprimer un channel | ❌ | ✅ | ✅ |
| Supprimer msg d'un autre | ❌ | ✅ | ✅ |
| Créer une invitation | ❌ | ✅ | ✅ |
| Gérer les rôles | ❌ | ❌ | ✅ |
| Transférer la propriété | ❌ | ❌ | ✅ |
| Quitter le serveur | ✅ | ✅ | ❌ |

## Tests

```bash
# Backend
cd server
cargo test

# Frontend
cd client
npm test
```

## Architecture

```
server/
├── Cargo.toml
├── .env.example
├── migrations/
│   └── 001_users.sql
├── src/
│   ├── main.rs          # Entry point, routes
│   ├── auth.rs          # JWT + Argon2
│   ├── db.rs            # PostgreSQL pool
│   ├── mongo.rs         # MongoDB messages
│   ├── handlers.rs      # CRUD handlers
│   ├── middleware.rs     # Auth middleware
│   ├── models.rs        # Structs/types
│   └── websocket.rs     # WebSocket handler
└── tests/
    └── api_tests.rs     # Integration tests

client/
├── src/
│   ├── app/             # Next.js App Router
│   ├── components/      # React components
│   ├── lib/             # API, auth, WS utilities
│   └── styles/          # CSS
└── package.json
```
