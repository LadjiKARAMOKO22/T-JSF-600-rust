'use client';

import { useRouter } from 'next/navigation';

interface ServersBarProps {
  currentServerId: string;
}

// MOCK - À remplacer par vraie liste de serveurs de l'utilisateur
const mockUserServers = [
  { id: '1', name: 'Mon Serveur', icon: '🎮' },
  { id: '2', name: 'Équipe Dev', icon: '💻' },
  { id: '3', name: 'Gaming Squad', icon: '🎯' },
];

export default function ServersBar({ currentServerId }: ServersBarProps) {
  const router = useRouter();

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
        {mockUserServers.map((server) => (
          <div
            key={server.id}
            className={`server-item ${currentServerId === server.id ? 'active' : ''}`}
            title={server.name}
            onClick={() => handleServerClick(server.id)}
          >
            <div className="server-item-icon">{server.icon}</div>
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