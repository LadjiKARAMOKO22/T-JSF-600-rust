'use client';

import { useState, useEffect } from 'react';
import ChatHeader from '@/components/ChatHeader';
import MessageList from '@/components/MessageList';
import ChatInput from '@/components/ChatInput';

interface Message {
  id: string;
  userId: string;
  username: string;
  content: string;
  timestamp: string;
}

interface ChatZoneProps {
  channelName: string;
  messages: Message[];
}

export default function ChatZone({ channelName, messages }: ChatZoneProps) {
  const [messageList, setMessageList] = useState(messages);

  // ✅ CRITIQUE : Met à jour les messages quand le channel change
  useEffect(() => {
    setMessageList(messages);
  }, [messages]);

  const handleSendMessage = (content: string) => {
    // TODO J6 : WebSocket emit message
    const newMessage = {
      id: String(Date.now()), // ID unique basé sur timestamp
      userId: 'current-user',
      username: 'Moi',
      content,
      timestamp: new Date().toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' }),
    };
    setMessageList([...messageList, newMessage]);
  };

  return (
    <div className="chat-zone">
      <ChatHeader channelName={channelName} />
      <MessageList messages={messageList} />
      <ChatInput onSendMessage={handleSendMessage} />
    </div>
  );
}