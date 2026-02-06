'use client';

import { useRouter } from 'next/navigation';
import { useState, useEffect } from 'react';
import { serversApi } from '@/lib/api';
import { Server } from '@/lib/types';

interface ServersBarProps {
  currentServerId: string;
}

export default function ServersBar({ currentServerId }: ServersBarProps) {
  const router = useRouter();
  const [servers, setServers] = useState<Server[]>([]);

  useEffect(() => {
    serversApi.getServers().then(setServers).catch(console.error);
  }, []);

  const handleServerClick = (serverId: string) => {
    router.push(`/chat/${serverId}`);
  };

  const handleHomeClick = () => {
    router.push('/servers');
  };

  return (
    <div className="servers-bar">
      <div className="servers-bar-header">
        <div
          className="rtc-logo"
          onClick={handleHomeClick}
          title="Retour aux serveurs"
        >
          🔴
        </div>
      </div>

      <div className="servers-list">
        {servers.map((server) => (
          <div
            key={server.id}
            className={`server-item ${currentServerId === server.id ? 'active' : ''}`}
            title={server.name}
            onClick={() => handleServerClick(server.id)}
          >
            <div className="server-item-icon">
              {server.name.charAt(0).toUpperCase()}
            </div>
          </div>
        ))}
      </div>

      <div className="servers-bar-footer">
        <button
          className="add-server-btn"
          title="Ajouter un serveur"
          onClick={handleHomeClick}
        >
          +
        </button>
      </div>
    </div>
  );
}
