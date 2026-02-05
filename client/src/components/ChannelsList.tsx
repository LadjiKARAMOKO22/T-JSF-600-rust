'use client';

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
}

export default function ChannelsList({
  channels,
  selectedChannelId,
  onChannelSelect,
  serverName,
}: ChannelsListProps) {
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
            <button className="add-channel-btn" title="Créer un channel">+</button>
          </div>

          <div className="channels-items">
            {channels.map((channel) => (
              <div
                key={channel.id}
                className={`channel-item ${selectedChannelId === channel.id ? 'active' : ''}`}
                onClick={() => onChannelSelect(channel.id)}
              >
                <span className="channel-hash">#</span>
                <span className="channel-name">{channel.name}</span>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}