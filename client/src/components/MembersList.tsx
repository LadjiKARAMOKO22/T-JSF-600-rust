'use client';

interface Member {
  id: string;
  username: string;
  role: 'owner' | 'admin' | 'member';
  online: boolean;
}

interface MembersListProps {
  members: Member[];
}

const roleIcons = {
  owner: '👑',
  admin: '🛡️',
  member: '',
};

const roleColors = {
  owner: '#dc2626',
  admin: '#ef4444',
  member: '#a3a3a3',
};

export default function MembersList({ members }: MembersListProps) {
  const onlineMembers = members.filter(m => m.online);
  const offlineMembers = members.filter(m => !m.online);

  return (
    <div className="members-list">
      <div className="members-header">
        <span className="members-count">MEMBRES — {members.length}</span>
      </div>

      <div className="members-content">
        {onlineMembers.length > 0 && (
          <div className="members-section">
            <div className="section-title">EN LIGNE — {onlineMembers.length}</div>
            {onlineMembers.map(member => (
              <div key={member.id} className="member-item">
                <div className="member-status online"></div>
                <span className="member-name" style={{ color: roleColors[member.role] }}>
                  {roleIcons[member.role]} {member.username}
                </span>
              </div>
            ))}
          </div>
        )}

        {offlineMembers.length > 0 && (
          <div className="members-section">
            <div className="section-title">HORS LIGNE — {offlineMembers.length}</div>
            {offlineMembers.map(member => (
              <div key={member.id} className="member-item">
                <div className="member-status offline"></div>
                <span className="member-name offline-name">
                  {roleIcons[member.role]} {member.username}
                </span>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}