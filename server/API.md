# API Documentation — RTC Discord Clone

**Base URL:** `http://localhost:8080`

**Authentication:** JWT Bearer Token  
Toutes les routes sauf `/health`, `/auth/register` et `/auth/login` nécessitent un header :
```
Authorization: Bearer <token>
```

---

## Health Check

### `GET /health`

Vérifie que le serveur est opérationnel.

**Réponse 200 :**
```json
{
  "status": "ok",
  "timestamp": "2026-02-02T08:00:00Z"
}
```

---

## Authentification

### `POST /auth/register`

Crée un nouveau compte utilisateur.

**Body :**
```json
{
  "username": "lucas",
  "email": "lucas@epitech.eu",
  "password": "secret123"
}
```

**Réponse 201 :**
```json
{
  "token": "eyJ...",
  "user": {
    "id": "uuid",
    "username": "lucas",
    "email": "lucas@epitech.eu"
  }
}
```

**Erreurs :**
- `409` — Email ou username déjà pris

---

### `POST /auth/login`

Connecte un utilisateur existant.

**Body :**
```json
{
  "email": "lucas@epitech.eu",
  "password": "secret123"
}
```

**Réponse 200 :**
```json
{
  "token": "eyJ...",
  "user": {
    "id": "uuid",
    "username": "lucas",
    "email": "lucas@epitech.eu"
  }
}
```

**Erreurs :**
- `401` — Email ou mot de passe invalide

---

### `GET /me` 🔒

Retourne les informations de l'utilisateur connecté.

**Réponse 200 :**
```json
{
  "id": "uuid",
  "username": "lucas",
  "email": "lucas@epitech.eu"
}
```

---

## Serveurs

### `POST /servers` 🔒

Crée un nouveau serveur. L'utilisateur connecté devient **Owner**.  
Un channel `#general` et un `invite_code` sont créés automatiquement.

**Body :**
```json
{
  "name": "Mon Serveur",
  "description": "Description optionnelle"
}
```

**Réponse 201 :**
```json
{
  "id": "uuid",
  "name": "Mon Serveur",
  "description": "Description optionnelle",
  "owner_id": "uuid",
  "invite_code": "Xk9mBz3Q",
  "created_at": "2026-02-02T08:00:00Z"
}
```

---

### `GET /servers` 🔒

Liste les serveurs dont l'utilisateur est membre.

**Réponse 200 :** `Server[]`

---

### `GET /servers/:id` 🔒

Détails d'un serveur (membre uniquement).

**Erreurs :**
- `403` — Pas membre du serveur
- `404` — Serveur introuvable

---

### `PUT /servers/:id` 🔒 (Owner)

Modifie le nom et/ou la description du serveur.

**Body :**
```json
{
  "name": "Nouveau nom",
  "description": "Nouvelle description"
}
```

**Erreurs :**
- `403` — Seul l'owner peut modifier

---

### `DELETE /servers/:id` 🔒 (Owner)

Supprime le serveur et toutes ses données (channels, membres, invitations).

**Réponse :** `204 No Content`

**Erreurs :**
- `403` — Seul l'owner peut supprimer

---

## Membres

### `POST /servers/:id/join` 🔒

Rejoint un serveur avec un code d'invitation.

**Body :**
```json
{
  "invite_code": "Xk9mBz3Q"
}
```

Le code peut être :
- Le code permanent du serveur (champ `invite_code`)
- Un code d'invitation créé via `POST /servers/:id/invitations`

**Réponse 201 :**
```json
{
  "id": "uuid",
  "user_id": "uuid",
  "server_id": "uuid",
  "role": "member",
  "joined_at": "2026-02-02T08:00:00Z"
}
```

**Erreurs :**
- `403` — Code d'invitation invalide
- `409` — Déjà membre du serveur
- `410` — Invitation expirée ou nombre max d'utilisations atteint

---

### `DELETE /servers/:id/leave` 🔒

Quitte un serveur.

**Réponse :** `204 No Content`

**Erreurs :**
- `403` — L'owner ne peut pas quitter (doit transférer la propriété ou supprimer le serveur)
- `404` — Pas membre de ce serveur

---

### `GET /servers/:id/members` 🔒

Liste les membres d'un serveur avec leurs rôles.

**Réponse 200 :** `ServerMember[]`

---

## Channels

### `POST /servers/:server_id/channels` 🔒 (Admin+)

Crée un channel dans un serveur.

**Body :**
```json
{
  "name": "dev"
}
```

**Réponse 201 :** `Channel`

**Erreurs :**
- `403` — Seul admin ou owner peut créer des channels

---

### `GET /servers/:server_id/channels` 🔒

Liste les channels d'un serveur (membre uniquement).

**Réponse 200 :** `Channel[]`

---

### `GET /channels/:id` 🔒

Détails d'un channel (membre du serveur parent uniquement).

---

### `PUT /channels/:id` 🔒 (Admin+)

Modifie le nom d'un channel.

**Body :**
```json
{
  "name": "nouveau-nom"
}
```

**Erreurs :**
- `403` — Seul admin ou owner peut modifier

---

### `DELETE /channels/:id` 🔒 (Admin+)

Supprime un channel.

**Réponse :** `204 No Content`

**Erreurs :**
- `403` — Seul admin ou owner peut supprimer

---

## Invitations

### `POST /servers/:server_id/invitations` 🔒 (Admin+)

Crée une invitation avec des contraintes optionnelles.

**Body :**
```json
{
  "max_uses": 10,
  "expires_in_hours": 24
}
```

Les deux champs sont optionnels :
- `max_uses: null` → utilisations illimitées
- `expires_in_hours: null` → pas d'expiration

**Réponse 201 :**
```json
{
  "id": "uuid",
  "server_id": "uuid",
  "code": "ELuYJP4Y",
  "created_by": "uuid",
  "expires_at": "2026-02-03T08:00:00Z",
  "max_uses": 10,
  "uses": 0,
  "created_at": "2026-02-02T08:00:00Z"
}
```

**Erreurs :**
- `403` — Seul admin ou owner peut créer des invitations

---

## Système de rôles

| Rôle | Permissions |
|------|------------|
| **member** | Voir serveurs/channels/membres, envoyer messages, quitter le serveur |
| **admin** | member + CRUD channels, créer invitations, supprimer messages |
| **owner** | admin + modifier/supprimer le serveur, gérer les rôles. Ne peut PAS quitter. |

Un seul **owner** par serveur. Assigné automatiquement à la création du serveur.

---

## Codes d'erreur

| Code | Signification |
|------|--------------|
| `200` | Succès |
| `201` | Créé avec succès |
| `204` | Supprimé (pas de body) |
| `401` | Non authentifié (token manquant ou invalide) |
| `403` | Interdit (permissions insuffisantes) |
| `404` | Ressource introuvable |
| `409` | Conflit (doublon) |
| `410` | Ressource expirée |
| `500` | Erreur serveur |
