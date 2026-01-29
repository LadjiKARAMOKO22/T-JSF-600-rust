import { Message } from "../data/mock";

export function MessageList({ messages }: { messages: Message[] }) {
  return (
    <div className="flex-1 overflow-auto p-4 space-y-3">
      {messages.map((m) => (
        <div key={m.id} className="flex gap-3">
          <div className="h-9 w-9 rounded-full bg-slate-700 flex items-center justify-center text-xs text-white">
            {m.author.slice(0, 1).toUpperCase()}
          </div>
          <div>
            <div className="text-sm">
              <span className="text-slate-100 font-semibold">{m.author}</span>{" "}
              <span className="text-slate-500 text-xs">{m.createdAt}</span>
            </div>
            <div className="text-slate-200 text-sm">{m.content}</div>
          </div>
        </div>
      ))}
    </div>
  );
}
