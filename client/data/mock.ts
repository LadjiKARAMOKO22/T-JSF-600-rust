export type Server = { id: string; name: string; icon?: string };
export type Channel = { id: string; serverId: string; name: string };
export type Message = {
  id: string;
  serverId: string;
  channelId: string;
  author: string;
  content: string;
  createdAt: string;
};

export const servers: Server[] = [
  { id: "s1", name: "EPITECH" },
  { id: "s2", name: "RTC Team" },
  { id: "s3", name: "Projet JSF" },
];

export const channels: Channel[] = [
  { id: "c1", serverId: "s1", name: "general" },
  { id: "c2", serverId: "s1", name: "annonces" },
  { id: "c3", serverId: "s2", name: "general" },
  { id: "c4", serverId: "s2", name: "frontend" },
  { id: "c5", serverId: "s3", name: "general" },
];

export const messages: Message[] = [
  { id: "m1", serverId: "s1", channelId: "c1", author: "Noemie", content: "J2 maquette prête ✅", createdAt: "10:05" },
  { id: "m2", serverId: "s1", channelId: "c1", author: "Lucas", content: "Nice, on branch sur l'API après.", createdAt: "10:06" },
  { id: "m3", serverId: "s2", channelId: "c4", author: "Ladji", content: "Pense au layout Discord 👍", createdAt: "10:07" },
];
