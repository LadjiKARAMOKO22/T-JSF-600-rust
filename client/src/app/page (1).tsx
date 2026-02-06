'use client';

import { use, useState, useEffect, useCallback, useRef } from 'react';
import { useRouter } from 'next/navigation';
import ServersBar from '@/components/ServersBar';
import ChannelsList from '@/components/ChannelsList';
import MembersList from '@/components/MembersList';
import MessageList from '@/components/MessageList';
import ChatInput from '@/components/ChatInput';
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

// Extraire un ID string propre depuis un objet MongoDB
function extractId(raw: any): string {
  if (!raw) return '';
  if (typeof raw === 'string') return raw;
  if (typeof raw === 'object') {
    if (raw.$oid) return raw.$oid;
    if (raw.toString && raw.toString() !== '[object Object]') return raw.toString();
  }
  return '';
}

function formatTime(dateStr: any): string {
  try {
    if (!dateStr) return '';
    if (typeof dateStr === 'object') {
      if (dateStr.$date) {
        const d = dateStr.$date;
        if (typeof d === 'object' && d.$numberLong) {
          return new Date(parseInt(d.$numberLong)).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
        }
        return new Date(d).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
      }
    }
    const d = new Date(dateStr);
    if (isNaN(d.getTime())) return '';
    return d.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
  } catch {
    return '';
  }
}

function parseMessage(m: any, index: number): DisplayMessage {
  const id = extractId(m._id) || extractId(m.id) || `msg-${index}-${Date.now()}`;
  return {
    id,
    userId: m.user_id || '',
    username: m.username || 'Inconnu',
    content: m.content || '',
    timestamp: formatTime(m.created_at),
  };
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
  const [loading, setLoading] = useState(true);

  const currentUser = getCurrentUser();
  const messageIdsRef = useRef<Set<string>>(new Set());
  const selectedChannelRef = useRef<string>('');

  useEffect(() => {
    selectedChannelRef.current = selectedChannel;
  }, [selectedChannel]);

  // Load server data
  useEffect(() => {
    if (!isAuthenticated()) {
      router.push('/login');
      return;
    }
    if (!serverId) return;

    const loadData = async () => {
      setLoading(true);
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
        console.error('Erreur chargement serveur:', e);
      } finally {
        setLoading(false);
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
        const displayMsgs: DisplayMessage[] = (msgs || []).map((m: any, i: number) => {
          const parsed = parseMessage(m, i);
          newIds.add(parsed.id);
          return parsed;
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

  // WebSocket - single connection, uses refs
  useEffect(() => {
    wsClient.connect();

    const handler = (event: WSEvent) => {
      switch (event.type) {
        case 'new_message': {
          const msg = event.data;
          if (msg.channel_id !== selectedChannelRef.current) return;

          const msgId = extractId(msg.id) || extractId(msg._id) || `ws-${Date.now()}`;
          if (messageIdsRef.current.has(msgId)) return;

          messageIdsRef.current.add(msgId);
          setMessages(prev => [...prev, {
            id: msgId,
            userId: msg.user_id || '',
            username: msg.username || 'Inconnu',
            content: msg.content || '',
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
          if (event.data?.user_id) {
            setOnlineUserIds(prev => new Set([...prev, event.data.user_id]));
          }
          break;
        }

        case 'user_offline': {
          if (event.data?.user_id) {
            setOnlineUserIds(prev => {
              const next = new Set(prev);
              next.delete(event.data.user_id);
              return next;
            });
          }
          break;
        }

        case 'user_typing': {
          const { user_id, username, channel_id } = event.data || {};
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

    const unsub = wsClient.onEvent(handler);
    return () => { unsub(); };
  }, []);

  // Send message via HTTP (not WS) to avoid duplicates
  const handleSendMessage = useCallback(async (content: string) => {
    if (!selectedChannel) return;
    await messagesApi.sendMessage(selectedChannel, { content });
  }, [selectedChannel]);

  const handleCreateChannel = useCallback(async (name: string) => {
    try {
      const ch = await channelsApi.createChannel(serverId, { name });
      setChannels(prev => [...prev, ch]);
      setSelectedChannel(ch.id);
    } catch (e: any) {
      console.error('Erreur creation channel:', e);
      alert('Erreur: ' + (e?.message || 'Impossible de creer le channel'));
    }
  }, [serverId]);

  const handleDeleteServer = useCallback(async () => {
    if (!confirm('Supprimer ce serveur ? Cette action est irreversible.')) return;
    try {
      await serversApi.deleteServer(serverId);
      router.push('/servers');
    } catch (e: any) {
      alert('Erreur: ' + (e?.message || 'Impossible de supprimer'));
    }
  }, [serverId, router]);

  const handleLeaveServer = useCallback(async () => {
    if (!confirm('Quitter ce serveur ?')) return;
    try {
      await serversApi.leaveServer(serverId);
      router.push('/servers');
    } catch (e: any) {
      alert('Erreur: ' + (e?.message || 'Impossible de quitter'));
    }
  }, [serverId, router]);

  const displayMembers = members.map(m => ({ ...m, online: onlineUserIds.has(m.id) }));
  const channelName = channels.find(c => c.id === selectedChannel)?.name || '';
  const myRole = members.find(m => m.id === currentUser?.id)?.role;

  if (loading) {
    return (
      <div className="chat-layout">
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', flex: 1, color: '#999' }}>
          Chargement...
        </div>
      </div>
    );
  }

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
        {/* Header avec menu parametres */}
        <div className="chat-header">
          <div className="chat-header-left">
            <span className="channel-hash">#</span>
            <h1 className="channel-title">{channelName}</h1>
          </div>
          <div className="chat-header-right" style={{ position: 'relative' }}>
            <button
              className="header-icon-btn"
              title="Parametres du serveur"
              onClick={(e) => { e.stopPropagation(); setShowSettings(!showSettings); }}
              style={{ cursor: 'pointer', fontSize: '18px', background: 'none', border: 'none', padding: '4px 8px' }}
            >⚙️</button>

            {showSettings && (
              <>
                <div
                  onClick={() => setShowSettings(false)}
                  style={{ position: 'fixed', inset: 0, zIndex: 99 }}
                />
                <div style={{
                  position: 'absolute',
                  top: '110%',
                  right: 0,
                  background: '#111214',
                  border: '1px solid #3f4147',
                  borderRadius: '8px',
                  padding: '6px 0',
                  minWidth: '220px',
                  zIndex: 100,
                  boxShadow: '0 8px 24px rgba(0,0,0,0.6)',
                }}>
                  {(myRole === 'owner' || myRole === 'admin') && (
                    <button
                      onClick={() => { setShowSettings(false); handleDeleteServer(); }}
                      style={{
                        display: 'block', width: '100%', padding: '10px 16px',
                        background: 'none', border: 'none', color: '#ed4245',
                        textAlign: 'left', cursor: 'pointer', fontSize: '14px',
                      }}
                      onMouseEnter={e => (e.currentTarget.style.background = '#2b2d31')}
                      onMouseLeave={e => (e.currentTarget.style.background = 'none')}
                    >🗑️ Supprimer le serveur</button>
                  )}
                  <button
                    onClick={() => { setShowSettings(false); handleLeaveServer(); }}
                    style={{
                      display: 'block', width: '100%', padding: '10px 16px',
                      background: 'none', border: 'none', color: '#ed4245',
                      textAlign: 'left', cursor: 'pointer', fontSize: '14px',
                    }}
                    onMouseEnter={e => (e.currentTarget.style.background = '#2b2d31')}
                    onMouseLeave={e => (e.currentTarget.style.background = 'none')}
                  >🚪 Quitter le serveur</button>
                </div>
              </>
            )}
          </div>
        </div>

        <MessageList messages={messages} />

        {typingUsers.size > 0 && (
          <div style={{ padding: '4px 16px', fontSize: '12px', color: '#888', fontStyle: 'italic' }}>
            {Array.from(typingUsers.values()).join(', ')} {typingUsers.size === 1 ? "est en train d'ecrire..." : "sont en train d'ecrire..."}
          </div>
        )}

        <ChatInput
          onSendMessage={handleSendMessage}
          onTyping={() => selectedChannel && wsClient.sendTyping(selectedChannel)}
        />
      </div>

      <MembersList members={displayMembers} />
    </div>
  );
}
