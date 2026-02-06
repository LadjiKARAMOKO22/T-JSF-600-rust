'use client';

import { useEffect, useRef } from 'react';

interface Message {
  id: string;
  userId: string;
  username: string;
  content: string;
  timestamp: string;
}

interface MessageListProps {
  messages: Message[];
}

// Sécuriser la key pour React (jamais un objet)
function safeKey(id: any, index: number): string {
  if (typeof id === 'string' && id.length > 0) return id;
  if (typeof id === 'object' && id !== null) {
    if (id.$oid) return id.$oid;
  }
  return `fallback-${index}`;
}

export default function MessageList({ messages }: MessageListProps) {
  const messagesEndRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, [messages]);

  if (messages.length === 0) {
    return (
      <div className="messages-container">
        <div className="empty-messages">
          <div className="empty-icon">💬</div>
          <h3>Aucun message pour le moment</h3>
          <p>Soyez le premier à envoyer un message dans ce channel !</p>
        </div>
      </div>
    );
  }

  return (
    <div className="messages-container">
      <div className="messages-list">
        {messages.map((message, index) => (
          <div key={safeKey(message.id, index)} className="message-item">
            <div className="message-avatar">
              {(message.username || '?').charAt(0).toUpperCase()}
            </div>
            <div className="message-content">
              <div className="message-header">
                <span className="message-username">{message.username}</span>
                <span className="message-timestamp">{message.timestamp}</span>
              </div>
              <div className="message-text">{message.content}</div>
            </div>
          </div>
        ))}
        <div ref={messagesEndRef} />
      </div>
    </div>
  );
}
