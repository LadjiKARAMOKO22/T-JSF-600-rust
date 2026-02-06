# WebSocket Specification - RTC

## Connexion

```
ws://localhost:3000/ws?token=<JWT_TOKEN>
```

Le token JWT est passé en query parameter. Le serveur vérifie l'authentification avant d'upgrader la connexion.

## Format des messages

Tous les messages sont au format JSON :

```json
{
  "type": "event_name",
  "data": { ... }
}
```

## Événements Client → Serveur

### `new_message` - Envoyer un message

```json
{
  "type": "new_message",
  "data": {
    "channel_id": "uuid-du-channel",
    "content": "Hello world!"
  }
}
```

Le serveur persiste le message en MongoDB et le broadcast à tous les clients connectés.

### `typing` / `user_typing` - Indicateur de frappe

```json
{
  "type": "typing",
  "data": {
    "channel_id": "uuid-du-channel"
  }
}
```

### `get_history` - Demander l'historique d'un channel

```json
{
  "type": "get_history",
  "data": {
    "channel_id": "uuid-du-channel"
  }
}
```

## Événements Serveur → Client

### `new_message` - Nouveau message reçu

```json
{
  "type": "new_message",
  "data": {
    "id": "mongodb-object-id",
    "channel_id": "uuid-du-channel",
    "user_id": "uuid-du-user",
    "username": "alice",
    "content": "Hello world!",
    "created_at": "2025-02-06T10:30:00Z"
  }
}
```

### `user_typing` - Un utilisateur est en train d'écrire

```json
{
  "type": "user_typing",
  "data": {
    "user_id": "uuid-du-user",
    "username": "bob",
    "channel_id": "uuid-du-channel"
  }
}
```

### `user_online` - Un utilisateur se connecte

```json
{
  "type": "user_online",
  "data": {
    "user_id": "uuid-du-user",
    "username": "alice"
  }
}
```

### `user_offline` - Un utilisateur se déconnecte

```json
{
  "type": "user_offline",
  "data": {
    "user_id": "uuid-du-user",
    "username": "alice"
  }
}
```

### `online_users` - Liste des utilisateurs en ligne (envoyé à la connexion)

```json
{
  "type": "online_users",
  "data": [
    { "user_id": "uuid-1", "username": "alice" },
    { "user_id": "uuid-2", "username": "bob" }
  ]
}
```

### `message_history` - Historique des messages d'un channel

```json
{
  "type": "message_history",
  "data": {
    "channel_id": "uuid-du-channel",
    "messages": [
      {
        "_id": "mongodb-id",
        "channel_id": "uuid",
        "user_id": "uuid",
        "username": "alice",
        "content": "First message",
        "created_at": "2025-02-06T10:00:00Z",
        "deleted": false
      }
    ]
  }
}
```

## Diagramme de séquence

```
Client A                    Server                    Client B
   |                          |                          |
   |-- WS connect (token) --> |                          |
   |<-- online_users ---------|                          |
   |                          |-- user_online (A) ------>|
   |                          |                          |
   |-- new_message ---------->|                          |
   |                          |-- [save to MongoDB] -----|
   |<-- new_message ----------|-- new_message ---------->|
   |                          |                          |
   |-- typing --------------->|                          |
   |                          |-- user_typing (A) ------>|
   |                          |                          |
   |-- disconnect ----------->|                          |
   |                          |-- user_offline (A) ----->|
```

## Gestion d'erreurs

- **Token invalide** : La connexion est refusée avec HTTP 401 avant l'upgrade WebSocket
- **Token expiré** : Même comportement, le client doit se reconnecter avec un nouveau token
- **Déconnexion** : Le serveur émet automatiquement `user_offline`
