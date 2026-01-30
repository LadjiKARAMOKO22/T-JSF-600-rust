import { useState } from "react";

export function ChatInput({ onSend }: { onSend: (content: string) => void }) {
  const [value, setValue] = useState("");

  return (
    <div className="p-4 border-t border-slate-800">
      <form
        onSubmit={(e) => {
          e.preventDefault();
          const v = value.trim();
          if (!v) return;
          onSend(v);
          setValue("");
        }}
        className="flex gap-2"
      >
        <input
          value={value}
          onChange={(e) => setValue(e.target.value)}
          placeholder="Message..."
          className="flex-1 rounded-lg bg-slate-800 text-slate-100 placeholder:text-slate-400 px-3 py-2 outline-none border border-slate-700 focus:border-indigo-500"
        />
        <button className="px-4 py-2 rounded-lg bg-indigo-600 hover:bg-indigo-500 text-white">
          Send
        </button>
      </form>
    </div>
  );
}
