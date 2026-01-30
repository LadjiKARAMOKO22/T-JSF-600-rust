import { useMemo, useState } from "react";
import { useRouter } from "next/router";
import { servers, channels, messages as seedMessages, Message } from "../../data/mock";
import { ServersBar } from "../../components/ServersBar";
import { ChannelsList } from "../../components/ChannelsList";
import { ChatHeader } from "../../components/ChatHeader";
import { MessageList } from "../../components/MessageList";
import { ChatInput } from "../../components/ChatInput";

export default function ChatPage() {
  const router = useRouter();
  const serverId = (router.query.id as string) || "";

  const server = servers.find((s) => s.id === serverId) || servers[0];
  const serverChannels = channels.filter((c) => c.serverId === server.id);

  const [activeChannelId, setActiveChannelId] = useState<string>(serverChannels[0]?.id || "");
  const [localMessages, setLocalMessages] = useState<Message[]>(seedMessages);

  // quand tu changes de serveur, reset sur le 1er channel
  useMemo(() => {
    if (!serverChannels.length) return;
    setActiveChannelId(serverChannels[0].id);
  }, [serverId]); // volontaire

  const visible = localMessages.filter(
    (m) => m.serverId === server.id && m.channelId === activeChannelId
  );

  return (
    <div className="min-h-screen flex bg-slate-950">
      <ServersBar servers={servers} activeId={server.id} />

      <ChannelsList
        channels={serverChannels}
        activeChannelId={activeChannelId}
        onSelect={setActiveChannelId}
      />

      <section className="flex-1 flex flex-col">
        <ChatHeader title={`${server.name} — #${serverChannels.find(c => c.id === activeChannelId)?.name || "general"}`} />
        <MessageList messages={visible} />
        <ChatInput
          onSend={(content) => {
            const newMsg: Message = {
              id: `m${Date.now()}`,
              serverId: server.id,
              channelId: activeChannelId,
              author: "Noemie",
              content,
              createdAt: new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }),
            };
            setLocalMessages((prev) => [...prev, newMsg]);
          }}
        />
      </section>
    </div>
  );
}
