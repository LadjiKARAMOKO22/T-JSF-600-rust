'use client';

interface ServerCardProps {
  server: {
    id: string;
    name: string;
    icon: string;
    memberCount: number;
  };
  onClick: () => void;
}

export default function ServerCard({ server, onClick }: ServerCardProps) {
  return (
    <div className="server-card" onClick={onClick}>
      <div className="server-icon">{server.icon}</div>
      <div className="server-info">
        <h3>{server.name}</h3>
        <p className="server-members">{server.memberCount} membres</p>
      </div>
      <button className="server-open-btn">
        Ouvrir →
      </button>
    </div>
  );
}