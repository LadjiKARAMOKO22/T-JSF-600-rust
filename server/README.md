# RTC Discord Clone — Backend API

> **Projet T-JSF-600-PAR_24** — Epitech  
> Stack : **Rust + Axum** | **PostgreSQL** | **JWT**

## Équipe

| Membre  | Rôle                     |
|---------|--------------------------|
| Lucas   | API REST (Servers, Channels, Members) |
| Zakary  | Auth + BDD (JWT, PostgreSQL)          |
| Ladji   | WebSocket (Messages temps réel)       |
| Noémie  | Frontend (Next.js + Tailwind)         |

---

## Prérequis

- **Rust** (1.75+) — [rustup.rs](https://rustup.rs)
- **PostgreSQL** (14+) — lancé et accessible
- **Visual Studio Build Tools** (Windows uniquement)

## Installation

```bash
# 1. Cloner le repo
git clone <repo_url>
cd server

# 2. Créer la base de données
psql -U postgres -c "CREATE DATABASE rtc_discord;"

# 3. Exécuter les migrations
psql -U postgres -d rtc_discord -f migrations/001_users.sql

# 4. Configurer .env
cp .env.example .env
# Modifier DATABASE_URL si nécessaire
```

### Fichier `.env`

```env
DATABASE_URL=postgres://postgres:password@localhost:5432/rtc_discord
JWT_SECRET=your_secret_key_here
JWT_EXPIRATION_HOURS=24
SERVER_PORT=8080
```

## Lancement

```bash
# Serveur de développement
cargo run

# Le serveur démarre sur http://localhost:8080
```

## Tests

```bash
# Lancer tous les tests (26 tests d'intégration)
cargo test -- --test-threads=1

# Les tests sont AUTONOMES : ils lancent leur propre serveur
# sur un port aléatoire. Pas besoin de lancer le serveur manuellement.
```

### Couverture des tests

| Catégorie      | Tests | Détail                                     |
|----------------|-------|--------------------------------------------|
| Health         | 1     | Endpoint /health                           |
| Auth           | 5     | Register, Login, Duplicate, Wrong password, /me |
| Servers        | 5     | Create, Auto-general, List mine only, Update, Delete |
| Members        | 7     | Join, Wrong code, Already member, Leave, Owner can't leave, List, Multiple servers |
| Channels       | 1     | CRUD admin-only (create, delete, permissions) |
| Invitations    | 2     | Create admin-only, Join with custom invite |
| Error Cases    | 5     | No auth 401, Non-member 403, Invalid token |
| **TOTAL**      | **26**|                                            |

---

## Architecture

```
src/
├── lib.rs          # Point d'entrée library — build_app()
├── main.rs         # Point d'entrée binaire
├── auth.rs         # JWT + Register/Login handlers
├── db.rs           # Connexion PostgreSQL
├── handlers.rs     # Tous les handlers HTTP (CRUD)
├── middleware.rs    # Middleware d'authentification JWT
├── models.rs       # Structs (User, Server, Channel, etc.)
├── utils.rs        # Utilitaires (invite code, validation)
└── websocket.rs    # WebSocket (TODO: Ladji)
tests/
└── api_tests.rs    # 26 tests d'intégration autonomes
migrations/
└── 001_users.sql   # Schéma PostgreSQL complet
```

## API Endpoints

### Routes publiques (pas de JWT)

| Méthode | Route            | Description          |
|---------|------------------|----------------------|
| GET     | `/health`        | Health check         |
| POST    | `/auth/register` | Créer un compte      |
| POST    | `/auth/login`    | Se connecter         |

### Routes protégées (JWT requis — `Authorization: Bearer <token>`)

| Méthode | Route                          | Permission | Description                   |
|---------|--------------------------------|------------|-------------------------------|
| GET     | `/me`                          | Tous       | Profil de l'utilisateur       |
| GET     | `/servers`                     | Tous       | Mes serveurs                  |
| POST    | `/servers`                     | Tous       | Créer un serveur (→ owner)    |
| GET     | `/servers/:id`                 | Membre     | Détails du serveur            |
| PUT     | `/servers/:id`                 | Owner      | Modifier le serveur           |
| DELETE  | `/servers/:id`                 | Owner      | Supprimer le serveur          |
| POST    | `/servers/:id/join`            | Tous       | Rejoindre (invite_code)       |
| DELETE  | `/servers/:id/leave`           | Membre*    | Quitter (*owner interdit)     |
| GET     | `/servers/:id/members`         | Membre     | Lister les membres            |
| POST    | `/servers/:id/channels`        | Admin+     | Créer un channel              |
| GET     | `/servers/:id/channels`        | Membre     | Lister les channels           |
| GET     | `/channels/:id`                | Membre     | Détails d'un channel          |
| PUT     | `/channels/:id`                | Admin+     | Modifier un channel           |
| DELETE  | `/channels/:id`                | Admin+     | Supprimer un channel          |
| POST    | `/servers/:id/invitations`     | Admin+     | Créer une invitation          |

## Système de rôles

| Rôle    | Permissions                                                    |
|---------|----------------------------------------------------------------|
| Member  | Voir serveurs/channels/membres, envoyer messages, quitter     |
| Admin   | Member + CRUD channels, créer invitations, supprimer messages  |
| Owner   | Admin + modifier/supprimer serveur, gérer rôles. **Ne peut pas quitter.** |

> ⚠️ Un serveur a exactement **1 Owner**. L'owner ne peut pas quitter.

## Base de données

### Tables PostgreSQL

```sql
-- users : comptes utilisateurs
-- servers : serveurs Discord
-- channels : channels dans un serveur
-- server_members : relation user ↔ server (avec rôle)
-- invitations : codes d'invitation (expiration, max uses)
```

### Auto-création

- Quand un serveur est créé → l'utilisateur devient **owner**
- Un channel **#general** est automatiquement créé

## WebSocket (Ladji)

> Documentation détaillée : voir `WEBSOCKET.md`

| Event          | Direction      | Description                    |
|----------------|----------------|--------------------------------|
| `new_message`  | Server → Client| Nouveau message dans un channel|
| `user_typing`  | Client → Server| L'utilisateur est en train d'écrire |
| `user_online`  | Server → Client| Statut de connexion            |

---

## Commandes utiles

```bash
# Formatter le code
cargo fmt

# Vérifier sans compiler
cargo check

# Lancer les tests
cargo test -- --test-threads=1

# Build release
cargo build --release
```
