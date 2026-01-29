import Link from "next/link";
import { Server } from "../data/mock";

export function ServersBar({ servers, activeId }: { servers: Server[]; activeId?: string }) {
  return (
    <aside className="w-20 bg-slate-950 border-r border-slate-800 flex flex-col gap-3 p-3">
      <Link href="/servers" className="h-12 w-12 rounded-2xl bg-slate-800 flex items-center justify-center text-white font-bold">
        R
      </Link>

      <div className="h-px bg-slate-800 my-1" />

      {servers.map((s) => {
        const active = s.id === activeId;
        return (
          <Link
            key={s.id}
            href={`/chat/${s.id}`}
            className={[
              "h-12 w-12 rounded-2xl flex items-center justify-center text-sm font-semibold transition",
              active ? "bg-indigo-600 text-white" : "bg-slate-800 text-slate-200 hover:bg-slate-700",
            ].join(" ")}
            title={s.name}
          >
            {s.name.slice(0, 2).toUpperCase()}
          </Link>
        );
      })}
    </aside>
  );
}
