'use client';

import { use, useState, useEffect, useCallback, useRef } from 'react';
import { useRouter } from 'next/navigation';
import ServersBar from '@/components/ServersBar';
import ChannelsList from '@/components/ChannelsList';
import ChatZone from '@/components/ChatZone';
import MembersList from '@/components/MembersList';
import { serversApi, channelsApi, messagesApi } from '@/lib/api';
import { isAuthenticated, getCurrentUser } from '@/lib/auth';
import wsClient from '@/lib/websocket';
import { WSEvent } from '@/lib/types';

interface DisplayMessage {
  id: string;
  userId: string;
  username: string;
  content: string;
  timestamp: string;
}

interface DisplayMember {
  id: string;
  username: string;
  role: 'owner' | 'admin' | 'member';
  online: boolean;
}

function formatTime(dateStr: any): string {
  try {
    if (!dateStr) return '';
    if (typeof dateStr === 'object' && dateStr.$date) {
      const d = dateStr.$date;
      if (typeof d === 'object' && d.$numberLong) {
        return new Date(parseInt(d.$numberLong)).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
      }
      return new Date(d).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
    }
    const d = new Date(dateStr);
    if (isNaN(d.getTime())) return '';
    return d.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
  } catch {
    return '';
  }
}

function parseMessageId(m: any): string {
  if (m._id) {
    if (typeof m._id === 'object' && m._id.$oid) return m._id.$oid;
    if (typeof m._id === 'string') return m._id;
  }
  if (m.id) return m.id;
  return crypto.randomUUID();
}

export default function ChatPage({ params }: { params: Promise<{ id: string }> }) {
  const { id: serverId } = use(params);
  const router = useRouter();

  const [channels, setChannels] = useState<any[]>([]);
  const [selectedChannel, setSelectedChannel] = useState<string>('');
  const [members, setMembers] = useState<DisplayMember[]>([]);
  const [messages, setMessages] = useState<DisplayMessage[]>([]);
  const [serverName, setServerName] = useState('');
  const [onlineUserIds, setOnlineUserIds] = useState<Set<string>>(new Set());
  const [typingUsers, setTypingUsers] = useState<Map<string, string>>(new Map());
  const [showSettings, setShowSettings] = useState(false);

  const currentUser = getCurrentUser();
  const messageIdsRef = useRef<Set<string>>(new Set());
  const selectedChannelRef = useRef<string>('');

  // Keep ref in sync
  useEffect(() => {
    selectedChannelRef.current = selectedChannel;
  }, [selectedChannel]);

  // Load server data
  useEffect(() => {
    if (!isAuthenticated()) {
      router.push('/login');
      return;
    }

    const loadData = async () => {
      try {
        const [server, chans, mems] = await Promise.all([
          serversApi.getServer(serverId),
          channelsApi.getChannels(serverId),
          serversApi.getMembers(serverId),
        ]);

        setServerName(server.name);
        setChannels(chans);
        setMembers(mems.map((m: any) => ({
          id: m.user_id,
          username: m.username,
          role: m.role,
          online: false,
        })));

        if (chans.length > 0) {
          setSelectedChannel(chans[0].id);
        }
      } catch (e: any) {
        console.error('Erreur chargement:', e);
      }
    };

    loadData();
  }, [serverId]);

  // Load messages via HTTP when channel changes
  useEffect(() => {
    if (!selectedChannel) return;

    const loadMessages = async () => {
      try {
        const msgs = await messagesApi.getMessages(selectedChannel);
        const newIds = new Set<string>();
        const displayMsgs: DisplayMessage[] = (msgs || []).map((m: any) => {
          const id = parseMessageId(m);
          newIds.add(id);
          return {
            id,
            userId: m.user_id,
            username: m.username,
            content: m.content,
            timestamp: formatTime(m.created_at),
          };
        });
        messageIdsRef.current = newIds;
        setMessages(displayMsgs);
      } catch (e: any) {
        console.error('Erreur chargement messages:', e);
        setMessages([]);
      }
    };

    loadMessages();
  }, [selectedChannel]);

  // WebSocket connection - single stable connection
  useEffect(() => {
    wsClient.connect();

    const handler = (event: WSEvent) => {
      switch (event.type) {
        case 'new_message': {
          const msg = event.data;
          const currentChannel = selectedChannelRef.current;
          if (msg.channel_id !== currentChannel) return;

          const msgId = msg.id || msg._id || '';
          if (!msgId || messageIdsRef.current.has(msgId)) return;

          messageIdsRef.current.add(msgId);
          setMessages(prev => [...prev, {
            id: msgId,
            userId: msg.user_id,
            username: msg.username,
            content: msg.content,
            timestamp: formatTime(msg.created_at || new Date().toISOString()),
          }]);
          break;
        }

        case 'online_users': {
          const ids = new Set<string>((event.data || []).map((u: any) => u.user_id));
          setOnlineUserIds(ids);
          break;
        }

        case 'user_online': {
          setOnlineUserIds(prev => new Set([...prev, event.data.user_id]));
          break;
        }

        case 'user_offline': {
          setOnlineUserIds(prev => {
            const next = new Set(prev);
            next.delete(event.data.user_id);
            return next;
          });
          break;
        }

        case 'user_typing': {
          const { user_id, username, channel_id } = event.data;
          if (channel_id === selectedChannelRef.current && user_id !== currentUser?.id) {
            setTypingUsers(prev => new Map(prev).set(user_id, username));
            setTimeout(() => {
              setTypingUsers(prev => {
                const next = new Map(prev);
                next.delete(user_id);
                return next;
              });
            }, 3000);
          }
          break;
        }
      }
    };

    const unsubscribe = wsClient.onEvent(handler);
    return () => { unsubscribe(); };
    // Empty deps = single connection, uses refs for current channel
  }, []);

  const displayMembers: DisplayMember[] = members.map(m => ({
    ...m,
    online: onlineUserIds.has(m.id),
  }));

  // Send message via HTTP POST (not WS) to avoid triple-send
  const handleSendMessage = useCallback(async (content: string) => {
    if (!selectedChannel) return;
    try {
      await messagesApi.sendMessage(selectedChannel, { content });
      // Message will appear via WS broadcast - no need to add locally
    } catch (e: any) {
      console.error('Erreur envoi message:', e);
    }
  }, [selectedChannel]);

  const handleCreateChannel = useCallback(async (name: string) => {
    try {
      const newChannel = await channelsApi.createChannel(serverId, { name });
      setChannels(prev => [...prev, newChannel]);
      setSelectedChannel(newChannel.id);
    } catch (e: any) {
      console.error('Erreur creation channel:', e);
      alert('Erreur lors de la création du channel');
    }
  }, [serverId]);

  const handleDeleteServer = useCallback(async () => {
    if (!confirm('Supprimer ce serveur ? Cette action est irréversible.')) return;
    try {
      await serversApi.deleteServer(serverId);
      router.push('/servers');
    } catch (e: any) {
      console.error('Erreur suppression:', e);
      alert('Erreur: ' + (e.message || 'Impossible de supprimer le serveur'));
    }
  }, [serverId, router]);

  const handleLeaveServer = useCallback(async () => {
    if (!confirm('Quitter ce serveur ?')) return;
    try {
      await serversApi.leaveServer(serverId);
      router.push('/servers');
    } catch (e: any) {
      console.error('Erreur:', e);
      alert('Erreur: ' + (e.message || 'Impossible de quitter le serveur'));
    }
  }, [serverId, router]);

  const channelName = channels.find(c => c.id === selectedChannel)?.name || '';
  const myRole = members.find(m => m.id === currentUser?.id)?.role;

  return (
    <div className="chat-layout">
      <ServersBar currentServerId={serverId} />

      <ChannelsList
        channels={channels.map(c => ({ id: c.id, name: c.name, serverId: c.server_id }))}
        selectedChannelId={selectedChannel}
        onChannelSelect={setSelectedChannel}
        serverName={serverName}
        onCreateChannel={handleCreateChannel}
      />

      <div className="chat-zone">
        {/* Header avec boutons fonctionnels */}
        <div className="chat-header">
          <div className="chat-header-left">
            <span className="channel-hash">#</span>
            <h1 className="channel-title">{channelName}</h1>
          </div>
          <div className="chat-header-right">
            <button className="header-icon-btn" title="Membres" onClick={() => {}}>👥</button>
            <div style={{ position: 'relative' }}>
              <button
                className="header-icon-btn"
                title="Paramètres du serveur"
                onClick={() => setShowSettings(!showSettings)}
              >⚙️</button>
              {showSettings && (
                <div style={{
                  position: 'absolute',
                  top: '100%',
                  right: 0,
                  background: '#1e1f22',
                  border: '1px solid #3f4147',
                  borderRadius: '8px',
                  padding: '8px 0',
                  minWidth: '200px',
                  zIndex: 100,
                  boxShadow: '0 8px 24px rgba(0,0,0,0.4)',
                }}>
                  {(myRole === 'owner' || myRole === 'admin') && (
                    <button
                      onClick={handleDeleteServer}
                      style={{
                        display: 'block',
                        width: '100%',
                        padding: '8px 16px',
                        background: 'none',
                        border: 'none',
                        color: '#ed4245',
                        textAlign: 'left',
                        cursor: 'pointer',
                        fontSize: '14px',
                      }}
                      onMouseEnter={(e) => (e.currentTarget.style.background = '#2b2d31')}
                      onMouseLeave={(e) => (e.currentTarget.style.background = 'none')}
                    >🗑 Supprimer le serveur</button>
                  )}
                  <button
                    onClick={handleLeaveServer}
                    style={{
                      display: 'block',
                      width: '100%',
                      padding: '8px 16px',
                      background: 'none',
                      border: 'none',
                      color: '#ed4245',
                      textAlign: 'left',
                      cursor: 'pointer',
                      fontSize: '14px',
                    }}
                    onMouseEnter={(e) => (e.currentTarget.style.background = '#2b2d31')}
                    onMouseLeave={(e) => (e.currentTarget.style.background = 'none')}
                  >🚪 Quitter le serveur</button>
                </div>
              )}
            </div>
          </div>
        </div>

        {/* Messages */}
        <div className="messages-container">
          {messages.map((msg) => (
            <div key={msg.id} className="message">
              <div className="message-avatar">
                {msg.username.charAt(0).toUpperCase()}
              </div>
              <div className="message-body">
                <div className="message-header">
                  <span className="message-author">{msg.username}</span>
                  <span className="message-time">{msg.timestamp}</span>
                </div>
                <div className="message-content">{msg.content}</div>
              </div>
            </div>
          ))}
        </div>

        {/* Typing indicator */}
        {typingUsers.size > 0 && (
          <div style={{ padding: '4px 16px', fontSize: '12px', color: '#888', fontStyle: 'italic' }}>
            {Array.from(typingUsers.values()).join(', ')} {typingUsers.size === 1 ? "est en train d'écrire..." : "sont en train d'écrire..."}
          </div>
        )}

        {/* Input */}
        <ChatInput
          onSendMessage={handleSendMessage}
          onTyping={() => selectedChannel && wsClient.sendTyping(selectedChannel)}
        />
      </div>

      <MembersList members={displayMembers} />

      {/* Click outside to close settings */}
      {showSettings && (
        <div
          style={{ position: 'fixed', inset: 0, zIndex: 50 }}
          onClick={() => setShowSettings(false)}
        />
      )}
    </div>
  );
}

// Inline ChatInput to avoid import issues
function ChatInput({ onSendMessage, onTyping }: { onSendMessage: (content: string) => void; onTyping?: () => void }) {
  const [message, setMessage] = useState('');
  const [isSending, setIsSending] = useState(false);
  const typingTimeout = useRef<NodeJS.Timeout | null>(null);

  const handleSend = async () => {
    const trimmed = message.trim();
    if (!trimmed || isSending) return;

    setIsSending(true);
    setMessage(''); // Clear immediately for UX
    try {
      await onSendMessage(trimmed);
    } catch (error) {
      console.error('Erreur envoi:', error);
      setMessage(trimmed); // Restore on error
    } finally {
      setIsSending(false);
    }
  };

  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault();
      handleSend();
    }
  };

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    setMessage(e.target.value);
    if (onTyping) {
      if (typingTimeout.current) clearTimeout(typingTimeout.current);
      typingTimeout.current = setTimeout(() => onTyping(), 300);
    }
  };

  return (
    <div className="chat-input-container">
      <div className="chat-input-wrapper">
        <input
          type="text"
          className="chat-input"
          placeholder="Envoyer un message..."
          value={message}
          onChange={handleChange}
          onKeyDown={handleKeyDown}
          disabled={isSending}
        />
        <button
          className="send-btn"
          onClick={handleSend}
          disabled={!message.trim() || isSending}
        >
          {isSending ? '⏳' : '➤'}
        </button>
      </div>
    </div>
  );
}
