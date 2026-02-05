export const mockServers = [
  { id: '1', name: 'Mon Serveur', icon: '🎮', memberCount: 12 },
  { id: '2', name: 'Équipe Dev', icon: '💻', memberCount: 5 },
  { id: '3', name: 'Gaming Squad', icon: '🎯', memberCount: 28 },
];

export const mockChannels = [
  { id: '1', name: 'général', serverId: '1' },
  { id: '2', name: 'random', serverId: '1' },
  { id: '3', name: 'dev', serverId: '1' },
];

export const mockMembers = [
  { id: '1', username: 'Alice', role: 'owner' as const, online: true },
  { id: '2', username: 'Bob', role: 'admin' as const, online: true },
  { id: '3', username: 'Diana', role: 'member' as const, online: true },
  { id: '4', username: 'Charlie', role: 'member' as const, online: false },
  { id: '5', username: 'Eve', role: 'member' as const, online: false },
];

export const mockMessages = [
  { id: '1', userId: '1', username: 'John', content: 'Salut l\'équipe !', timestamp: '14:32' },
  { id: '2', userId: '2', username: 'Alice', content: 'Hey ! Ça va ?', timestamp: '14:35' },
];

// 🆕 AJOUT : Messages par channel
export const mockMessagesByChannel: Record<string, typeof mockMessages> = {
  '1': [ // général
    { id: '1', userId: '1', username: 'John', content: 'Salut l\'équipe !', timestamp: '14:32' },
    { id: '2', userId: '2', username: 'Alice', content: 'Hey ! Ça va ?', timestamp: '14:35' },
  ],
  '2': [ // random
    { id: '3', userId: '1', username: 'John', content: 'Quelqu\'un pour jouer ?', timestamp: '15:10' },
    { id: '4', userId: '3', username: 'Diana', content: 'Go je suis dispo !', timestamp: '15:12' },
  ],
  '3': [ // dev
    { id: '5', userId: '2', username: 'Alice', content: 'Bug sur la prod...', timestamp: '16:00' },
    { id: '6', userId: '3', username: 'Diana', content: 'Je regarde ça', timestamp: '16:05' },
    { id: '7', userId: '1', username: 'John', content: 'Merci Diana !', timestamp: '16:06' },
  ],
};