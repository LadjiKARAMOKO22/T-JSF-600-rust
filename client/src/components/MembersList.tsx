'use client';

interface Member {
  id: string;
  username: string;
  role: 'owner' | 'admin' | 'member';
  online: boolean;
}

interface MembersListProps {
  members: Member[];
  typingUserIds?: Set<string>;
}

const roleIcons: Record<string, string> = {
  owner: '👑',
  admin: '🛡️',
  member: '',
};

const roleColors: Record<string, string> = {
  owner: '#dc2626',
  admin: '#ef4444',
  member: '#a3a3a3',
};

function TypingDots() {
  return (
    <span style={{ display: 'inline-flex', alignItems: 'center', marginLeft: '6px', gap: '2px' }}>
      {[0, 1, 2].map(i => (
        <span
          key={i}
          style={{
            width: '4px',
            height: '4px',
            borderRadius: '50%',
            backgroundColor: '#5865f2',
            display: 'inline-block',
            animation: `typingBounce 1.2s ease-in-out ${i * 0.2}s infinite`,
          }}
        />
      ))}
      <style>{`
        @keyframes typingBounce {
          0%, 60%, 100% { transform: translateY(0); opacity: 0.4; }
          30% { transform: translateY(-4px); opacity: 1; }
        }
      `}</style>
    </span>
  );
}

export default function MembersList({ members, typingUserIds }: MembersListProps) {
  const typing = typingUserIds || new Set<string>();
  const onlineMembers = members.filter(m => m.online);
  const offlineMembers = members.filter(m => !m.online);

  const renderMember = (member: Member) => {
    const isTyping = typing.has(member.id);
    return (
      <div key={member.id} className="member-item">
        <div className={`member-status ${member.online ? 'online' : 'offline'}`}></div>
        <span
          className={`member-name ${!member.online ? 'offline-name' : ''}`}
          style={{
            color: member.online ? roleColors[member.role] : undefined,
            display: 'flex',
            alignItems: 'center',
            flex: 1,
          }}
        >
          {roleIcons[member.role]} {member.username}
          {isTyping && <TypingDots />}
        </span>
        {isTyping && (
          <span style={{ fontSize: '10px', color: '#5865f2', fontStyle: 'italic', whiteSpace: 'nowrap' }}>
            écrit...
          </span>
        )}
      </div>
    );
  };

  return (
    <div className="members-list">
      <div className="members-header">
        <span className="members-count">MEMBRES — {members.length}</span>
      </div>

      <div className="members-content">
        {onlineMembers.length > 0 && (
          <div className="members-section">
            <div className="section-title">EN LIGNE — {onlineMembers.length}</div>
            {onlineMembers.map(renderMember)}
          </div>
        )}

        {offlineMembers.length > 0 && (
          <div className="members-section">
            <div className="section-title">HORS LIGNE — {offlineMembers.length}</div>
            {offlineMembers.map(renderMember)}
          </div>
        )}
      </div>
    </div>
  );
}
