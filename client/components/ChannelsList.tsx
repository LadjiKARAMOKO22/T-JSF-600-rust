import { Channel } from "../data/mock";

export function ChannelsList({
  channels,
  activeChannelId,
  onSelect,
}: {
  channels: Channel[];
  activeChannelId?: string;
  onSelect: (id: string) => void;
}) {
  return (
    <aside className="w-64 bg-slate-900 border-r border-slate-800 p-4">
      <div className="text-slate-200 font-semibold">Channels</div>
      <div className="mt-3 flex flex-col gap-1">
        {channels.map((c) => {
          const active = c.id === activeChannelId;
          return (
            <button
              key={c.id}
              onClick={() => onSelect(c.id)}
              className={[
                "text-left px-3 py-2 rounded-lg text-sm transition",
                active ? "bg-slate-800 text-white" : "text-slate-300 hover:bg-slate-800/60",
              ].join(" ")}
            >
              # {c.name}
            </button>
          );
        })}
      </div>
    </aside>
  );
}
