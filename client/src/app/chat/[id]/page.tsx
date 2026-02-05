'use client';

import { use, useState } from 'react';
import ServersBar from '@/components/ServersBar';
import ChannelsList from '@/components/ChannelsList';
import ChatZone from '@/components/ChatZone';
import MembersList from '@/components/MembersList';
import { mockChannels, mockMembers, mockMessagesByChannel } from '@/lib/mock';

export default function ChatPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = use(params);
  
  const [selectedChannel, setSelectedChannel] = useState('1');
  const [channels] = useState(mockChannels);
  const [members] = useState(mockMembers);

  // ✅ Messages dynamiques selon le channel sélectionné
  const currentMessages = mockMessagesByChannel[selectedChannel] || [];

  return (
    <div className="chat-layout">
      <ServersBar currentServerId={id} />
      
      <ChannelsList
        channels={channels}
        selectedChannelId={selectedChannel}
        onChannelSelect={setSelectedChannel}
        serverName="Mon Serveur"
      />

      <ChatZone
        channelName={channels.find(c => c.id === selectedChannel)?.name || ''}
        messages={currentMessages}
      />

      <MembersList members={members} />
    </div>
  );
}