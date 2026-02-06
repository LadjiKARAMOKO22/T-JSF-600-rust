'use client';

import { useState } from 'react';

interface Channel {
  id: string;
  name: string;
  serverId: string;
}

interface ChannelsListProps {
  channels: Channel[];
  selectedChannelId: string;
  onChannelSelect: (channelId: string) => void;
  serverName: string;
  onCreateChannel?: (name: string) => void;
  onDeleteChannel?: (channelId: string) => void;
  userRole?: 'owner' | 'admin' | 'member';
}

export default function ChannelsList({
  channels,
  selectedChannelId,
  onChannelSelect,
  serverName,
  onCreateChannel,
  onDeleteChannel,
  userRole,
}: ChannelsListProps) {
  const [showInput, setShowInput] = useState(false);
  const [newName, setNewName] = useState('');
  const [hoveredId, setHoveredId] = useState<string | null>(null);

  // ★ Seuls owner et admin peuvent créer/supprimer des channels
  const canManage = userRole === 'owner' || userRole === 'admin';

  const handleCreate = () => {
    const name = newName.trim();
    if (name && onCreateChannel) {
      onCreateChannel(name);
      setNewName('');
      setShowInput(false);
    }
  };

  const handleDelete = (e: React.MouseEvent, channelId: string, channelName: string) => {
    e.stopPropagation(); // Ne pas sélectionner le channel
    if (!onDeleteChannel) return;
    if (!confirm(`Supprimer le channel #${channelName} ?`)) return;
    onDeleteChannel(channelId);
  };

  return (
    <div className="channels-list">
      <div className="channels-header">
        <h2>{serverName}</h2>
        <button className="server-dropdown">▼</button>
      </div>

      <div className="channels-content">
        <div className="channels-section">
          <div className="section-header">
            <span className="section-title">CHANNELS TEXTE</span>
            {/* ★ Bouton + visible uniquement pour owner/admin */}
            {canManage && (
              <button
                className="add-channel-btn"
                title="Créer un channel"
                onClick={() => setShowInput(!showInput)}
              >+</button>
            )}
          </div>

          {showInput && canManage && (
            <div style={{
              padding: '8px',
              margin: '4px 0 8px 0',
              background: '#111214',
              borderRadius: '6px',
              border: '1px solid #5865f2',
            }}>
              <div style={{ fontSize: '11px', color: '#b5bac1', marginBottom: '6px', fontWeight: 600 }}>
                NOUVEAU CHANNEL
              </div>
              <div style={{ display: 'flex', gap: '4px' }}>
                <input
                  type="text"
                  value={newName}
                  onChange={(e) => setNewName(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') handleCreate();
                    if (e.key === 'Escape') { setShowInput(false); setNewName(''); }
                  }}
                  placeholder="nouveau-channel"
                  autoFocus
                  style={{
                    flex: 1,
                    background: '#1e1f22',
                    border: '1px solid #3f4147',
                    borderRadius: '4px',
                    color: '#fff',
                    padding: '6px 8px',
                    fontSize: '13px',
                  }}
                />
                <button
                  onClick={handleCreate}
                  style={{
                    background: '#5865f2',
                    color: '#fff',
                    border: 'none',
                    borderRadius: '4px',
                    padding: '6px 12px',
                    cursor: 'pointer',
                    fontSize: '12px',
                    fontWeight: 600,
                  }}
                >Créer</button>
                <button
                  onClick={() => { setShowInput(false); setNewName(''); }}
                  style={{
                    background: '#4e5058',
                    color: '#fff',
                    border: 'none',
                    borderRadius: '4px',
                    padding: '6px 8px',
                    cursor: 'pointer',
                    fontSize: '12px',
                  }}
                >✕</button>
              </div>
            </div>
          )}

          <div className="channels-items">
            {channels.map((channel) => (
              <div
                key={channel.id}
                className={`channel-item ${selectedChannelId === channel.id ? 'active' : ''}`}
                onClick={() => onChannelSelect(channel.id)}
                onMouseEnter={() => setHoveredId(channel.id)}
                onMouseLeave={() => setHoveredId(null)}
                style={{ position: 'relative', display: 'flex', alignItems: 'center' }}
              >
                <span className="channel-hash">#</span>
                <span className="channel-name" style={{ flex: 1 }}>{channel.name}</span>

                {/* ★ Bouton supprimer visible au hover, uniquement pour owner/admin */}
                {canManage && hoveredId === channel.id && (
                  <button
                    onClick={(e) => handleDelete(e, channel.id, channel.name)}
                    title="Supprimer ce channel"
                    style={{
                      background: 'none',
                      border: 'none',
                      color: '#ed4245',
                      cursor: 'pointer',
                      fontSize: '14px',
                      padding: '0 4px',
                      opacity: 0.7,
                      lineHeight: 1,
                    }}
                    onMouseEnter={(e) => { e.currentTarget.style.opacity = '1'; }}
                    onMouseLeave={(e) => { e.currentTarget.style.opacity = '0.7'; }}
                  >🗑️</button>
                )}
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
