'use client';

import { useState } from 'react';
import { useRouter } from 'next/navigation';
import ServerCard from '@/components/ServerCard';
import CreateServerModal from '@/components/CreateServerModal';
import JoinServerModal from '@/components/JoinServerModal';
import EmptyServers from '@/components/EmptyServers';
import LoadingSkeleton from '@/components/LoadingSkeleton';
import { mockServers } from '@/lib/mock';

export default function ServersPage() {
  const router = useRouter();
  const [servers, setServers] = useState(mockServers);
  const [loading, setLoading] = useState(false);
  const [showCreateModal, setShowCreateModal] = useState(false);
  const [showJoinModal, setShowJoinModal] = useState(false);

  const handleServerClick = (serverId: string) => {
    router.push(`/chat/${serverId}`);
  };

  const handleCreateServer = (name: string, description: string) => {
    const newServer = {
      id: String(servers.length + 1),
      name,
      icon: '🆕',
      memberCount: 1,
    };
    setServers([...servers, newServer]);
    setShowCreateModal(false);
  };

  const handleJoinServer = (inviteCode: string) => {
    console.log('Join with code:', inviteCode);
    setShowJoinModal(false);
  };

  return (
    <div className="servers-page">
      <header className="servers-header">
        <h1>Mes serveurs</h1>
        <div className="servers-actions">
          <button 
            className="btn-primary-red"
            onClick={() => setShowCreateModal(true)}
          >
            + Créer un serveur
          </button>
          <button 
            className="btn-secondary"
            onClick={() => setShowJoinModal(true)}
          >
            Rejoindre via code
          </button>
        </div>
      </header>

      <div className="servers-content">
        {loading ? (
          <LoadingSkeleton count={3} type="server-card" />
        ) : servers.length === 0 ? (
          <EmptyServers onCreateClick={() => setShowCreateModal(true)} />
        ) : (
          <div className="servers-grid">
            {servers.map((server) => (
              <ServerCard
                key={server.id}
                server={server}
                onClick={() => handleServerClick(server.id)}
              />
            ))}
          </div>
        )}
      </div>

      {showCreateModal && (
        <CreateServerModal
          onClose={() => setShowCreateModal(false)}
          onCreate={handleCreateServer}
        />
      )}

      {showJoinModal && (
        <JoinServerModal
          onClose={() => setShowJoinModal(false)}
          onJoin={handleJoinServer}
        />
      )}
    </div>
  );
}