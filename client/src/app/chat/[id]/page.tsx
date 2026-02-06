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
import { Channel, WSEvent } from '@/lib/types';

// ---- Types ----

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

// ---- Helpers ----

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
    if (typeof dateStr === 'object' && dateStr.$date) {
      const d = dateStr.$date;
      if (typeof d === 'object' && d.$numberLong)
        return new Date(parseInt(d.$numberLong)).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
      return new Date(d).toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
    }
    const d = new Date(dateStr);
    return isNaN(d.getTime()) ? '' : d.toLocaleTimeString('fr-FR', { hour: '2-digit', minute: '2-digit' });
  } catch { return ''; }
}

// ---- Page ----

export default function ChatPage({ params }: { params: Promise<{ id: string }> }) {
  const { id: serverId } = use(params);
  const router = useRouter();

  const [channels, setChannels] = useState<Channel[]>([]);
  const [selectedChannel, setSelectedChannel] = useState<string>('');
  const [members, setMembers] = useState<DisplayMember[]>([]);
  const [messages, setMessages] = useState<DisplayMessage[]>([]);
  const [serverName, setServerName] = useState('');
  const [inviteCode, setInviteCode] = useState('');
  const [onlineUserIds, setOnlineUserIds] = useState<Set<string>>(new Set());
  const [typingUsers, setTypingUsers] = useState<Map<string, string>>(new Map());
  const [showSettings, setShowSettings] = useState(false);
  const [showInviteModal, setShowInviteModal] = useState(false);
  const [inviteCopied, setInviteCopied] = useState(false);
  const [loading, setLoading] = useState(true);

  const currentUser = getCurrentUser();
  const messageIdsRef = useRef<Set<string>>(new Set());

  // ★ Ref pour éviter la stale closure dans le handler WS
  const selectedChannelRef = useRef('');
  useEffect(() => { selectedChannelRef.current = selectedChannel; }, [selectedChannel]);

  // Timers typing par user (cleanup auto)
  const typingTimersRef = useRef<Map<string, ReturnType<typeof setTimeout>>>(new Map());
  useEffect(() => {
    return () => { typingTimersRef.current.forEach(t => clearTimeout(t)); };
  }, []);

  // ---- Load server data ----
  useEffect(() => {
    if (!isAuthenticated()) {
      router.push('/login');
      return;
    }

    const loadData = async () => {
      setLoading(true);
      try {
        const [server, chans, mems] = await Promise.all([
          serversApi.getServer(serverId),
          channelsApi.getChannels(serverId),
          serversApi.getMembers(serverId),
        ]);

        setServerName(server.name);
        setInviteCode(server.invite_code || '');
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
      } finally {
        setLoading(false);
      }
    };

    loadData();
  }, [serverId]);

  // ---- Load messages when channel changes ----
  useEffect(() => {
    if (!selectedChannel) return;

    const loadMessages = async () => {
      try {
        const msgs = await messagesApi.getMessages(selectedChannel);
        const ids = new Set<string>();
        const displayMsgs: DisplayMessage[] = (msgs || []).map((m: any, i: number) => {
          const id = extractId(m._id) || extractId(m.id) || `msg-${i}-${Date.now()}`;
          ids.add(id);
          return {
            id,
            userId: m.user_id || '',
            username: m.username || 'Inconnu',
            content: m.content || '',
            timestamp: formatTime(m.created_at),
          };
        });
        messageIdsRef.current = ids;
        setMessages(displayMsgs);
      } catch (e: any) {
        console.error('Erreur chargement messages:', e);
        setMessages([]);
      }
    };

    loadMessages();
  }, [selectedChannel]);

  // ---- ★ WebSocket — DEPS VIDES = handler stable ----
  // On utilise selectedChannelRef au lieu de selectedChannel
  // pour que le handler ne soit jamais recréé/détruit
  // → les événements online/offline ne sont JAMAIS perdus
  useEffect(() => {
    wsClient.connect();

    const handler = (event: WSEvent) => {
      switch (event.type) {
        case 'new_message': {
          const msg = event.data;
          // ★ Utilise le ref, pas la variable (stale closure fix)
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
          // Retirer typing quand message envoyé
          if (msg.user_id) {
            const timer = typingTimersRef.current.get(msg.user_id);
            if (timer) { clearTimeout(timer); typingTimersRef.current.delete(msg.user_id); }
            setTypingUsers(prev => {
              if (!prev.has(msg.user_id)) return prev;
              const n = new Map(prev); n.delete(msg.user_id); return n;
            });
          }
          break;
        }

        // ★ Online status — pas de filtre par channel, c'est global
        case 'online_users':
          setOnlineUserIds(new Set<string>((event.data || []).map((u: any) => u.user_id)));
          break;

        case 'user_online':
          if (event.data?.user_id)
            setOnlineUserIds(prev => new Set([...prev, event.data.user_id]));
          break;

        case 'user_offline':
          if (event.data?.user_id)
            setOnlineUserIds(prev => {
              const s = new Set(prev); s.delete(event.data.user_id); return s;
            });
          break;

        // ★ Typing — expire après 5s, timer par user
        case 'user_typing': {
          const { user_id, username, channel_id } = event.data || {};
          if (channel_id !== selectedChannelRef.current) break;
          if (user_id === currentUser?.id) break;

          setTypingUsers(prev => new Map(prev).set(user_id, username));

          // Reset timer 5s pour ce user
          const oldTimer = typingTimersRef.current.get(user_id);
          if (oldTimer) clearTimeout(oldTimer);
          const newTimer = setTimeout(() => {
            typingTimersRef.current.delete(user_id);
            setTypingUsers(prev => {
              if (!prev.has(user_id)) return prev;
              const n = new Map(prev); n.delete(user_id); return n;
            });
          }, 5000);
          typingTimersRef.current.set(user_id, newTimer);
          break;
        }
      }
    };

    // ★ wsClient.onEvent rejoue le cache online_users automatiquement
    const unsub = wsClient.onEvent(handler);
    return () => { unsub(); };
  }, []); // ← DEPS VIDES : le handler vit toute la durée de la page

  // ---- Actions ----

  const handleSendMessage = useCallback(async (content: string) => {
    if (!selectedChannel) return;
    // HTTP POST (pas WS) pour éviter le triple envoi
    await messagesApi.sendMessage(selectedChannel, { content });
  }, [selectedChannel]);

  const handleCreateChannel = useCallback(async (name: string) => {
    try {
      const newChannel = await channelsApi.createChannel(serverId, { name });
      setChannels(prev => [...prev, newChannel]);
      setSelectedChannel(newChannel.id);
    } catch (e: any) {
      console.error('Erreur creation channel:', e);
      alert('Erreur: ' + (e?.message || 'Impossible de créer le channel'));
    }
  }, [serverId]);

  const handleDeleteChannel = useCallback(async (channelId: string) => {
    try {
      await channelsApi.deleteChannel(channelId);
      setChannels(prev => {
        const remaining = prev.filter(c => c.id !== channelId);
        if (selectedChannel === channelId && remaining.length > 0) {
          setSelectedChannel(remaining[0].id);
        } else if (remaining.length === 0) {
          setSelectedChannel('');
        }
        return remaining;
      });
    } catch (e: any) {
      alert('Erreur: ' + (e?.message || 'Impossible de supprimer le channel'));
    }
  }, [selectedChannel]);

  const handleDeleteServer = useCallback(async () => {
    if (!confirm('Supprimer ce serveur ? Cette action est irréversible.')) return;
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

  const handleCopyInvite = useCallback(() => {
    navigator.clipboard.writeText(inviteCode).then(() => {
      setInviteCopied(true);
      setTimeout(() => setInviteCopied(false), 2000);
    }).catch(() => {});
  }, [inviteCode]);

  // ---- Derived state ----
  const displayMembers = members.map(m => ({ ...m, online: onlineUserIds.has(m.id) }));
  const channelName = channels.find(c => c.id === selectedChannel)?.name || '';
  const myRole = members.find(m => m.id === currentUser?.id)?.role;
  const typingUserIds = new Set(typingUsers.keys());
  const typingNames = Array.from(typingUsers.values());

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

      {/* ★ ChannelsList avec userRole + onDeleteChannel */}
      <ChannelsList
        channels={channels.map(c => ({ id: c.id, name: c.name, serverId: c.server_id }))}
        selectedChannelId={selectedChannel}
        onChannelSelect={setSelectedChannel}
        serverName={serverName}
        onCreateChannel={handleCreateChannel}
        onDeleteChannel={handleDeleteChannel}
        userRole={myRole}
      />

      <div className="chat-zone">
        {/* ===== HEADER avec inviter + settings ===== */}
        <div className="chat-header">
          <div className="chat-header-left">
            <span className="channel-hash">#</span>
            <h1 className="channel-title">{channelName}</h1>
          </div>
          <div className="chat-header-right" style={{ position: 'relative', display: 'flex', gap: '8px', alignItems: 'center' }}>
            {/* Bouton Inviter */}
            <button
              onClick={(e) => { e.stopPropagation(); setShowInviteModal(true); setShowSettings(false); }}
              style={{
                cursor: 'pointer', fontSize: '13px', background: '#248046', color: '#fff',
                border: 'none', padding: '4px 12px', borderRadius: '4px', fontWeight: 600,
              }}
            >
              👤+ Inviter
            </button>

            {/* Bouton Settings */}
            <button
              onClick={(e) => { e.stopPropagation(); setShowSettings(!showSettings); setShowInviteModal(false); }}
              className="header-icon-btn"
              title="Paramètres"
              style={{ cursor: 'pointer', fontSize: '18px', background: 'none', border: 'none', padding: '4px 8px' }}
            >
              ⚙️
            </button>

            {/* Dropdown settings */}
            {showSettings && (<>
              <div onClick={() => setShowSettings(false)} style={{ position: 'fixed', inset: 0, zIndex: 99 }} />
              <div style={{
                position: 'absolute', top: '110%', right: 0, background: '#111214',
                border: '1px solid #3f4147', borderRadius: '8px', padding: '6px 0',
                minWidth: '220px', zIndex: 100, boxShadow: '0 8px 24px rgba(0,0,0,0.6)',
              }}>
                {(myRole === 'owner' || myRole === 'admin') && (
                  <button
                    onClick={() => { setShowSettings(false); handleDeleteServer(); }}
                    style={{
                      display: 'block', width: '100%', padding: '10px 16px', background: 'none',
                      border: 'none', color: '#ed4245', textAlign: 'left', cursor: 'pointer', fontSize: '14px',
                    }}
                    onMouseEnter={e => (e.currentTarget.style.background = '#2b2d31')}
                    onMouseLeave={e => (e.currentTarget.style.background = 'none')}
                  >
                    🗑️ Supprimer le serveur
                  </button>
                )}
                <button
                  onClick={() => { setShowSettings(false); handleLeaveServer(); }}
                  style={{
                    display: 'block', width: '100%', padding: '10px 16px', background: 'none',
                    border: 'none', color: '#ed4245', textAlign: 'left', cursor: 'pointer', fontSize: '14px',
                  }}
                  onMouseEnter={e => (e.currentTarget.style.background = '#2b2d31')}
                  onMouseLeave={e => (e.currentTarget.style.background = 'none')}
                >
                  🚪 Quitter le serveur
                </button>
              </div>
            </>)}

            {/* Modal invitation */}
            {showInviteModal && (<>
              <div onClick={() => setShowInviteModal(false)} style={{ position: 'fixed', inset: 0, zIndex: 99, background: 'rgba(0,0,0,0.5)' }} />
              <div style={{
                position: 'fixed', top: '50%', left: '50%', transform: 'translate(-50%,-50%)',
                background: '#2b2d31', borderRadius: '12px', padding: '24px', minWidth: '400px',
                zIndex: 100, boxShadow: '0 8px 32px rgba(0,0,0,0.8)',
              }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '16px' }}>
                  <h3 style={{ color: '#fff', margin: 0, fontSize: '18px' }}>Inviter des amis sur {serverName}</h3>
                  <button onClick={() => setShowInviteModal(false)} style={{ background: 'none', border: 'none', color: '#b5bac1', cursor: 'pointer', fontSize: '20px' }}>✕</button>
                </div>
                <div style={{ fontSize: '12px', color: '#b5bac1', marginBottom: '8px', fontWeight: 700, textTransform: 'uppercase' }}>
                  Code d&apos;invitation
                </div>
                {inviteCode ? (
                  <div style={{ display: 'flex', alignItems: 'center', gap: '8px', background: '#1e1f22', borderRadius: '6px', padding: '8px 12px' }}>
                    <code style={{ flex: 1, color: '#00b0f4', fontSize: '16px', fontWeight: 600, letterSpacing: '1px', userSelect: 'all' }}>
                      {inviteCode}
                    </code>
                    <button
                      onClick={handleCopyInvite}
                      style={{
                        background: inviteCopied ? '#248046' : '#5865f2', color: '#fff', border: 'none',
                        borderRadius: '4px', padding: '8px 16px', cursor: 'pointer', fontSize: '13px',
                        fontWeight: 600, minWidth: '80px',
                      }}
                    >
                      {inviteCopied ? '✓ Copié !' : 'Copier'}
                    </button>
                  </div>
                ) : (
                  <div style={{ color: '#888', fontStyle: 'italic' }}>Aucun code disponible</div>
                )}
                <div style={{ fontSize: '12px', color: '#888', marginTop: '12px' }}>
                  Partagez ce code pour inviter vos amis depuis la page Serveurs.
                </div>
              </div>
            </>)}
          </div>
        </div>

        {/* ===== MESSAGES ===== */}
        <MessageList messages={messages} />

        {/* ===== TYPING INDICATOR ===== */}
        <div style={{ minHeight: '24px', padding: '2px 16px' }}>
          {typingNames.length > 0 && (
            <div style={{ fontSize: '12px', color: '#b5bac1', fontStyle: 'italic', display: 'flex', alignItems: 'center', gap: '6px' }}>
              <span style={{ display: 'inline-flex', gap: '2px', alignItems: 'center' }}>
                {[0, 1, 2].map(i => (
                  <span key={i} style={{
                    width: '5px', height: '5px', borderRadius: '50%', backgroundColor: '#5865f2',
                    display: 'inline-block', animation: `typingBounce 1.2s ease-in-out ${i * 0.2}s infinite`,
                  }} />
                ))}
              </span>
              <span>
                <strong style={{ color: '#fff', fontStyle: 'normal' }}>{typingNames.join(', ')}</strong>
                {typingNames.length === 1 ? " est en train d'écrire..." : " sont en train d'écrire..."}
              </span>
              <style>{`@keyframes typingBounce { 0%, 60%, 100% { transform: translateY(0); opacity: 0.4; } 30% { transform: translateY(-4px); opacity: 1; } }`}</style>
            </div>
          )}
        </div>

        {/* ===== INPUT ===== */}
        <ChatInput
          onSendMessage={handleSendMessage}
          onTyping={() => selectedChannel && wsClient.sendTyping(selectedChannel)}
        />
      </div>

      {/* ★ MembersList avec typing indicators */}
      <MembersList members={displayMembers} typingUserIds={typingUserIds} />
    </div>
  );
}
